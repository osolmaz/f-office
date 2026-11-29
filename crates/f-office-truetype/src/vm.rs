//! The instruction interpreter: its stack, storage, control values, functions and zones, the
//! run loop with flow control, and the helpers that measure and move points (OpenType
//! specification, "The TrueType instruction set").

mod arith;
mod delta;
mod flow;
mod info;
mod iup;
mod measure;
mod moves;
mod setters;

use crate::Error;
use crate::math::{dot14, mul_div};
use crate::state::GraphicsState;
use crate::zone::{TOUCHED_X, TOUCHED_Y, Zone};
use std::sync::Arc;

/// The grid along x that rounding goes to in a glyph program (**X grid**).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum XGrid {
    /// Whole pixels, as bi-level rendering rounds.
    Whole,
    /// Sixteen parts of a pixel, the grid of the device-width mode: Microsoft's public paper
    /// on the TrueType instructions under ClearType gives sixteen.
    Fine,
}

impl XGrid {
    /// The parts of a pixel that the grid has along x.
    pub(crate) const fn parts_per_pixel(self) -> i32 {
        match self {
            Self::Whole => 1,
            Self::Fine => 16,
        }
    }
}

/// The most instructions that one program may run, functions included.
const BUDGET: u32 = 5_000_000;

/// The deepest nesting of function calls.
const DEPTH: u32 = 64;

/// Which program runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Program {
    /// The font program, `fpgm`.
    Font,
    /// The control value program, `prep`.
    ControlValue,
    /// A glyph program.
    Glyph,
}

/// The interpreter's state.
#[derive(Debug)]
pub(crate) struct Vm {
    pub(crate) gs: GraphicsState,
    pub(crate) stack: Vec<i32>,
    stack_limit: usize,
    pub(crate) storage: Vec<i32>,
    pub(crate) cvt: Vec<i32>,
    pub(crate) functions: Vec<Option<Arc<[u8]>>>,
    definitions: Vec<Option<Arc<[u8]>>>,
    /// The twilight zone (0) and the glyph zone (1).
    pub(crate) zones: [Zone; 2],
    pub(crate) ppem: i32,
    pub(crate) units_per_em: i32,
    pub(crate) program: Program,
    /// The grid along x that rounding goes to in a glyph program: whole pixels, or the fine
    /// grid of the device-width mode.
    pub(crate) x_grid: XGrid,
    budget: u32,
    depth: u32,
}

impl Vm {
    /// An interpreter for a font with these limits, at `ppem` pixels per em.
    pub(crate) fn new(limits: crate::font::Limits, ppem: i32, units_per_em: i32) -> Self {
        Self {
            gs: GraphicsState::default(),
            stack: Vec::new(),
            stack_limit: usize::from(limits.stack).max(256) + 32,
            storage: vec![0; usize::from(limits.storage)],
            cvt: Vec::new(),
            functions: vec![None; usize::from(limits.function_defs)],
            definitions: vec![None; 256],
            zones: [
                Zone::empty(usize::from(limits.twilight_points)),
                Zone::default(),
            ],
            ppem,
            units_per_em,
            program: Program::Font,
            x_grid: XGrid::Whole,
            budget: BUDGET,
            depth: 0,
        }
    }

    /// Runs `code` as the program `program` from its start, with a fresh instruction budget.
    pub(crate) fn run_program(&mut self, program: Program, code: &[u8]) -> Result<(), Error> {
        self.program = program;
        self.budget = BUDGET;
        self.depth = 0;
        self.stack.clear();
        self.run(code)
    }

    /// Runs `code` to its end.
    fn run(&mut self, code: &[u8]) -> Result<(), Error> {
        let mut ip = 0;
        while ip < code.len() {
            self.budget = self.budget.checked_sub(1).ok_or(Error::Limit)?;
            ip = self.step(code, ip)?;
        }
        Ok(())
    }

    /// Runs the instruction at `ip` and returns where the next one starts.
    fn step(&mut self, code: &[u8], ip: usize) -> Result<usize, Error> {
        let op = *code.get(ip).ok_or(Error::Flow)?;
        match op {
            0x40 | 0x41 | 0xB0..=0xBF => self.push_inline(code, ip, op),
            0x58 => self.if_(code, ip),
            0x1B => flow::skip_to_end(code, ip),
            0x59 => Ok(ip + 1),
            0x1C | 0x78 | 0x79 => self.jump(code, ip, op),
            0x2C => self.define_function(code, ip),
            0x89 => self.define_instruction(code, ip),
            0x2A | 0x2B => self.call(op).map(|()| ip + 1),
            _ => self.execute(op).map(|()| ip + 1),
        }
    }

    /// Runs the instruction `op`, which takes no inline data and does not change the flow.
    fn execute(&mut self, op: u8) -> Result<(), Error> {
        match op {
            0x00..=0x0F | 0x86 | 0x87 => self.vectors(op),
            0x10..=0x1F | 0x3D | 0x4D | 0x4E | 0x5E | 0x5F | 0x76 | 0x77 | 0x7A | 0x7C..=0x7E => {
                self.setters(op)
            }
            0x85 | 0x8D | 0x8E | 0x4F | 0x7F => self.controls(op),
            0x20..=0x26 | 0x8A => self.stack_op(op),
            0x42..=0x45 | 0x70 => self.storage_op(op),
            0x50..=0x57 | 0x5A..=0x5C | 0x60..=0x6F | 0x8B | 0x8C => self.arithmetic(op),
            0x46..=0x4C => self.measure(op),
            0x88 => self.get_info(),
            0x5D | 0x71..=0x75 => self.delta(op),
            0x30 | 0x31 => self.interpolate_untouched(op),
            0x27 | 0x29 | 0x2E | 0x2F | 0x32..=0x3C | 0x3E | 0x3F | 0x80..=0x82 | 0xC0..=0xFF => {
                self.moves(op)
            }
            _ => self.defined(op),
        }
    }

    /// Runs the instruction definition of `op`, or fails for an undefined opcode.
    fn defined(&mut self, op: u8) -> Result<(), Error> {
        let code = self
            .definitions
            .get(usize::from(op))
            .and_then(Clone::clone)
            .ok_or(Error::Opcode(op))?;
        self.nested(&code)
    }

    /// Whether the device-width mode of a glyph program leaves out a delta, or a pixel shift
    /// inside a function, of `point` of the zone that zone pointer `pointer` points to: all but
    /// those of a point already touched along y, with the freedom vector along y.
    pub(crate) fn leaves_out_in_device_width(&self, pointer: usize, point: usize) -> bool {
        if self.x_grid == XGrid::Whole || self.program != Program::Glyph {
            return false;
        }
        let touched = self
            .zone(pointer)
            .ok()
            .and_then(|z| z.touched.get(point).copied())
            .is_some_and(|t| t & crate::zone::TOUCHED_Y != 0);
        !(self.gs.freedom.0 == 0 && touched)
    }

    /// Runs `code` one call deeper. Each call takes one instruction of the budget, so that a
    /// `LOOPCALL` of an empty function is bounded by it too.
    fn nested(&mut self, code: &[u8]) -> Result<(), Error> {
        self.budget = self.budget.checked_sub(1).ok_or(Error::Limit)?;
        self.depth += 1;
        if self.depth > DEPTH {
            return Err(Error::Limit);
        }
        let result = self.run(code);
        self.depth -= 1;
        result
    }

    /// Pushes `value`.
    pub(crate) fn push(&mut self, value: i32) -> Result<(), Error> {
        if self.stack.len() >= self.stack_limit {
            return Err(Error::Stack);
        }
        self.stack.push(value);
        Ok(())
    }

    /// Pops the top value.
    pub(crate) fn pop(&mut self) -> Result<i32, Error> {
        self.stack.pop().ok_or(Error::Stack)
    }

    /// Pops the top value as an index, such as a point or a storage location.
    pub(crate) fn pop_index(&mut self) -> Result<usize, Error> {
        usize::try_from(self.pop()?).map_err(|_| Error::Range)
    }

    /// The zone that zone pointer `z` (0, 1 or 2) points to.
    pub(crate) fn zone(&self, z: usize) -> Result<&Zone, Error> {
        let zone = *self.gs.zp.get(z).ok_or(Error::Range)?;
        self.zones.get(zone).ok_or(Error::Range)
    }

    /// The zone that zone pointer `z` points to, to change.
    pub(crate) fn zone_mut(&mut self, z: usize) -> Result<&mut Zone, Error> {
        let zone = *self.gs.zp.get(z).ok_or(Error::Range)?;
        self.zones.get_mut(zone).ok_or(Error::Range)
    }

    /// Whether zone pointer `z` points to the twilight zone.
    pub(crate) fn in_twilight(&self, z: usize) -> bool {
        self.gs.zp.get(z) == Some(&0)
    }

    /// The projection of the vector `v` on the projection vector.
    pub(crate) fn project(&self, v: (i32, i32)) -> i32 {
        dot14(v, self.gs.projection)
    }

    /// The projection of the vector `v` on the dual projection vector.
    pub(crate) fn dual_project(&self, v: (i32, i32)) -> i32 {
        dot14(v, self.gs.dual)
    }

    /// Rounds the distance `d` by the round state.
    pub(crate) fn round(&self, d: i32) -> i32 {
        if self.fine_x() {
            let parts = self.x_grid.parts_per_pixel();
            return self.gs.round.apply(d.saturating_mul(parts)) / parts;
        }
        self.gs.round.apply(d)
    }

    /// Moves point `p` of the zone of pointer `z` along the freedom vector, so that its
    /// projection on the projection vector changes by `distance`.
    pub(crate) fn move_point(&mut self, z: usize, p: usize, distance: i32) -> Result<(), Error> {
        let (fx, fy) = self.gs.freedom;
        let dot = dot14(self.gs.freedom, self.gs.projection);
        if dot == 0 {
            return Ok(());
        }
        let dx = mul_div(distance, fx, dot);
        let dy = mul_div(distance, fy, dot);
        self.shift_point(z, p, (dx, dy))
    }

    /// Moves point `p` of the zone of pointer `z` by `(dx, dy)`, touching it along each axis
    /// that the freedom vector has a part in.
    pub(crate) fn shift_point(
        &mut self,
        z: usize,
        p: usize,
        step: (i32, i32),
    ) -> Result<(), Error> {
        let (fx, fy) = self.gs.freedom;
        let mut touch = 0;
        if fx != 0 {
            touch |= TOUCHED_X;
        }
        if fy != 0 {
            touch |= TOUCHED_Y;
        }
        self.zone_mut(z)?.shift(p, step, touch)
    }

    /// The font-unit value `v` scaled to 26.6 pixels at the interpreter's size.
    /// Whether the fine grid along x applies: a glyph program that moves points along x, which
    /// is the freedom vector in the ClearType direction of Microsoft's paper, whatever the
    /// projection vector. The strokes of an italic face are measured across their slant and
    /// moved along x.
    pub(crate) fn fine_x(&self) -> bool {
        self.x_grid == XGrid::Fine && self.program == Program::Glyph && self.gs.freedom.1 == 0
    }

    /// The control value cut-in: on the fine grid along x, the same part of its value.
    pub(crate) fn cut_in(&self) -> i32 {
        if self.fine_x() {
            self.gs.cut_in / self.x_grid.parts_per_pixel()
        } else {
            self.gs.cut_in
        }
    }

    /// The font-unit value `v` scaled to 26.6 pixels at the interpreter's size.
    pub(crate) fn scale(&self, v: i32) -> i32 {
        scaled(v, self.ppem, self.units_per_em)
    }
}

/// The font-unit value `v` of a face with `units_per_em` units per em scaled to 26.6 pixels at
/// `ppem` pixels per em, a half rounded away from zero.
pub(crate) fn scaled(v: i32, ppem: i32, units_per_em: i32) -> i32 {
    mul_div(v, ppem.saturating_mul(64), units_per_em.max(1))
}

#[cfg(test)]
mod tests;
