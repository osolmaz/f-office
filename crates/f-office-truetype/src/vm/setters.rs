//! The instructions that set the vectors and the other graphics state variables, and the
//! control instructions `SCANCTRL`, `SCANTYPE`, `INSTCTRL`, `DEBUG` and `AA`.

use super::{Program, Vm};
use crate::Error;
use crate::math::{UNIT, normalize};
use crate::round::Round;

/// Which vector an instruction sets.
#[derive(Clone, Copy)]
enum Target {
    Projection,
    Freedom,
    Both,
}

impl Vm {
    /// `SVTCA`, `SPVTCA`, `SFVTCA`, `SPVTL`, `SFVTL`, `SPVFS`, `SFVFS`, `GPV`, `GFV`, `SFVTPV`,
    /// `ISECT` and `SDPVTL`.
    pub(super) fn vectors(&mut self, op: u8) -> Result<(), Error> {
        let axis = |op: u8| if op & 1 == 0 { (0, UNIT) } else { (UNIT, 0) };
        match op {
            0x00..=0x05 => {
                let target = match op >> 1 {
                    0 => Target::Both,
                    1 => Target::Projection,
                    _ => Target::Freedom,
                };
                self.set_vector(target, axis(op));
                Ok(())
            }
            0x06 | 0x07 => self.vector_to_line(Target::Projection, op & 1 == 1, false),
            0x08 | 0x09 => self.vector_to_line(Target::Freedom, op & 1 == 1, false),
            0x86 | 0x87 => self.vector_to_line(Target::Projection, op & 1 == 1, true),
            0x0A | 0x0B => self.vector_from_stack(op),
            0x0C => self.push_vector(self.gs.projection),
            0x0D => self.push_vector(self.gs.freedom),
            0x0E => {
                self.gs.freedom = self.gs.projection;
                Ok(())
            }
            _ => self.intersect(),
        }
    }

    /// Sets the projection vector (and the dual vector with it), the freedom vector, or both.
    fn set_vector(&mut self, target: Target, v: (i32, i32)) {
        if matches!(target, Target::Projection | Target::Both) {
            self.gs.projection = v;
            self.gs.dual = v;
        }
        if matches!(target, Target::Freedom | Target::Both) {
            self.gs.freedom = v;
        }
    }

    /// `SPVTL`, `SFVTL` and `SDPVTL`: the vector from point p1 (zp2) to point p2 (zp1), turned
    /// a quarter turn counter-clockwise when `perpendicular`. `SDPVTL` takes the dual vector from
    /// the original points.
    fn vector_to_line(
        &mut self,
        target: Target,
        perpendicular: bool,
        dual: bool,
    ) -> Result<(), Error> {
        let p1 = self.pop_index()?;
        let p2 = self.pop_index()?;
        let line = |a: (i32, i32), b: (i32, i32)| {
            let (x, y) = (b.0.saturating_sub(a.0), b.1.saturating_sub(a.1));
            let (x, y) = if perpendicular { (-y, x) } else { (x, y) };
            normalize(x, y).unwrap_or((UNIT, 0))
        };
        let current = line(self.zone(2)?.current(p1)?, self.zone(1)?.current(p2)?);
        self.set_vector(target, current);
        if dual {
            self.gs.dual = line(self.zone(2)?.original(p1)?, self.zone(1)?.original(p2)?);
        }
        Ok(())
    }

    /// `SPVFS` and `SFVFS`: the vector from y (popped first) and x.
    fn vector_from_stack(&mut self, op: u8) -> Result<(), Error> {
        let y = self.pop()?;
        let x = self.pop()?;
        let v = normalize(x, y).ok_or(Error::Arithmetic)?;
        let target = if op == 0x0A {
            Target::Projection
        } else {
            Target::Freedom
        };
        self.set_vector(target, v);
        Ok(())
    }

    /// `GPV` and `GFV`: pushes x, then y.
    fn push_vector(&mut self, (x, y): (i32, i32)) -> Result<(), Error> {
        self.push(x)?;
        self.push(y)
    }

    /// `ISECT`: moves point p (zp2) to where line a0-a1 (zp1) crosses line b0-b1 (zp0), or to
    /// the middle of the four points when the lines are parallel.
    fn intersect(&mut self) -> Result<(), Error> {
        let b1 = self.pop_index()?;
        let b0 = self.pop_index()?;
        let a1 = self.pop_index()?;
        let a0 = self.pop_index()?;
        let p = self.pop_index()?;
        let (a0, a1) = (self.zone(1)?.current(a0)?, self.zone(1)?.current(a1)?);
        let (b0, b1) = (self.zone(0)?.current(b0)?, self.zone(0)?.current(b1)?);
        let to = crossing((a0, a1), (b0, b1));
        let zone = self.zone_mut(2)?;
        let point = zone.current.get_mut(p).ok_or(Error::Range)?;
        *point = to;
        let flags = zone.touched.get_mut(p).ok_or(Error::Range)?;
        *flags |= crate::zone::TOUCHED_X | crate::zone::TOUCHED_Y;
        Ok(())
    }

    /// `SRP0` to `SSW`, the round states, `FLIPON`, `FLIPOFF`, `SDB`, `SDS` and `SANGW`.
    pub(super) fn setters(&mut self, op: u8) -> Result<(), Error> {
        match op {
            0x10..=0x12 => {
                let p = self.pop_index()?;
                *self
                    .gs
                    .rp
                    .get_mut(usize::from(op - 0x10))
                    .ok_or(Error::Range)? = p;
            }
            0x13..=0x16 => self.zone_pointer(op)?,
            0x17 => self.gs.loop_count = self.pop()?,
            0x1A => self.gs.min_distance = self.pop()?,
            0x1D => self.gs.cut_in = self.pop()?,
            0x1E => self.gs.single_width_cut_in = self.pop()?,
            0x1F => {
                let v = self.pop()?;
                self.gs.single_width = self.scale(v);
            }
            0x4D | 0x4E => self.gs.auto_flip = op == 0x4D,
            0x5E => self.gs.delta_base = self.pop()?,
            0x5F => self.gs.delta_shift = self.pop()?,
            0x76 | 0x77 => {
                let n = self.pop()?;
                self.gs.round = Round::super_round(n, op == 0x77);
            }
            0x7E => {
                self.pop()?;
            }
            _ => self.gs.round = round_state(op),
        }
        Ok(())
    }

    /// `SZP0`, `SZP1`, `SZP2` and `SZPS`.
    fn zone_pointer(&mut self, op: u8) -> Result<(), Error> {
        let zone = self.pop_index()?;
        if zone > 1 {
            return Err(Error::Range);
        }
        match op {
            0x16 => self.gs.zp = [zone; 3],
            _ => {
                *self
                    .gs
                    .zp
                    .get_mut(usize::from(op - 0x13))
                    .ok_or(Error::Range)? = zone;
            }
        }
        Ok(())
    }

    /// `SCANCTRL`, `SCANTYPE`, `INSTCTRL`, `DEBUG` and `AA`. Scan conversion does not change
    /// points, so only `INSTCTRL` has an effect here.
    pub(super) fn controls(&mut self, op: u8) -> Result<(), Error> {
        if op != 0x8E {
            self.pop()?;
            return Ok(());
        }
        let selector = self.pop()?;
        let value = self.pop()?;
        let bit = match selector {
            1 => 1,
            2 => 2,
            3 => 4,
            _ => return Ok(()),
        };
        if self.program == Program::Glyph && selector != 3 {
            return Ok(());
        }
        if value & bit != 0 {
            self.gs.instruct_control |= bit;
        } else {
            self.gs.instruct_control &= !bit;
        }
        Ok(())
    }
}

/// The round state of `RTG`, `RTHG`, `RTDG`, `RDTG`, `RUTG` or `ROFF`.
fn round_state(op: u8) -> Round {
    match op {
        0x19 => Round::HALF_GRID,
        0x3D => Round::DOUBLE_GRID,
        0x7D => Round::DOWN,
        0x7C => Round::UP,
        0x7A => Round::Off,
        _ => Round::GRID,
    }
}

/// Where the line a0-a1 crosses the line b0-b1, or the middle of the four points when they are
/// parallel.
fn crossing(a: ((i32, i32), (i32, i32)), b: ((i32, i32), (i32, i32))) -> (i32, i32) {
    let ((a0x, a0y), (a1x, a1y)) = a;
    let ((b0x, b0y), (b1x, b1y)) = b;
    let (dax, day) = (i64::from(a1x - a0x), i64::from(a1y - a0y));
    let (dbx, dby) = (i64::from(b1x - b0x), i64::from(b1y - b0y));
    let denominator = dax * dby - day * dbx;
    if denominator == 0 {
        let x = (i64::from(a0x) + i64::from(a1x) + i64::from(b0x) + i64::from(b1x)) / 4;
        let y = (i64::from(a0y) + i64::from(a1y) + i64::from(b0y) + i64::from(b1y)) / 4;
        return (crate::math::saturate(x), crate::math::saturate(y));
    }
    let (dx, dy) = (i64::from(b0x - a0x), i64::from(b0y - a0y));
    let numerator = dx * dby - dy * dbx;
    let at = |start: i32, delta: i64| {
        let product = i128::from(delta) * i128::from(numerator);
        let value = i128::from(start) + product / i128::from(denominator);
        i32::try_from(value).unwrap_or(start)
    };
    (at(a0x, dax), at(a0y, day))
}
