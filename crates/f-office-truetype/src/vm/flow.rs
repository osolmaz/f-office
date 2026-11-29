//! Pushes from the instruction stream, `IF`, `ELSE`, the jumps, function and instruction
//! definitions and calls.

use super::{Program, Vm};
use crate::Error;
use crate::font::i16_at;
use std::sync::Arc;

/// Where the instruction after the one at `ip` starts, skipping its inline data.
pub(super) fn next(code: &[u8], ip: usize) -> Result<usize, Error> {
    let op = *code.get(ip).ok_or(Error::Flow)?;
    let length = match op {
        0x40 => 2 + usize::from(*code.get(ip + 1).ok_or(Error::Flow)?),
        0x41 => 2 + 2 * usize::from(*code.get(ip + 1).ok_or(Error::Flow)?),
        0xB0..=0xB7 => 2 + usize::from(op - 0xB0),
        0xB8..=0xBF => 3 + 2 * usize::from(op - 0xB8),
        _ => 1,
    };
    Ok(ip + length)
}

/// Where the code continues after skipping from the `IF` or `ELSE` at `ip`: after the
/// matching `ELSE` when `stop_at_else`, else after the matching `EIF`.
fn skip(code: &[u8], ip: usize, stop_at_else: bool) -> Result<usize, Error> {
    let mut depth = 0usize;
    let mut at = next(code, ip)?;
    loop {
        let op = *code.get(at).ok_or(Error::Flow)?;
        match op {
            0x58 => depth += 1,
            0x1B if depth == 0 && stop_at_else => return next(code, at),
            0x59 if depth == 0 => return next(code, at),
            0x59 => depth -= 1,
            _ => {}
        }
        at = next(code, at)?;
    }
}

/// Where the code continues after an `ELSE` that the true branch reached: after its `EIF`.
pub(super) fn skip_to_end(code: &[u8], ip: usize) -> Result<usize, Error> {
    skip(code, ip, false)
}

/// The end of the definition that starts after `ip`: the index of its `ENDF`.
fn definition_end(code: &[u8], ip: usize) -> Result<usize, Error> {
    let mut at = next(code, ip)?;
    loop {
        match *code.get(at).ok_or(Error::Flow)? {
            0x2D => return Ok(at),
            0x2C | 0x89 => return Err(Error::Flow),
            _ => at = next(code, at)?,
        }
    }
}

impl Vm {
    /// `NPUSHB`, `NPUSHW`, `PUSHB` and `PUSHW`.
    pub(super) fn push_inline(&mut self, code: &[u8], ip: usize, op: u8) -> Result<usize, Error> {
        let (count, start, words) = match op {
            0x40 | 0x41 => (
                usize::from(*code.get(ip + 1).ok_or(Error::Flow)?),
                ip + 2,
                op == 0x41,
            ),
            0xB0..=0xB7 => (usize::from(op - 0xB0) + 1, ip + 1, false),
            _ => (usize::from(op - 0xB8) + 1, ip + 1, true),
        };
        for i in 0..count {
            let value = if words {
                i32::from(i16_at(code, start + 2 * i).ok_or(Error::Flow)?)
            } else {
                i32::from(*code.get(start + i).ok_or(Error::Flow)?)
            };
            self.push(value)?;
        }
        next(code, ip)
    }

    /// `IF`: runs on when the popped value is true, else after the matching `ELSE` or `EIF`.
    pub(super) fn if_(&mut self, code: &[u8], ip: usize) -> Result<usize, Error> {
        if self.pop()? != 0 {
            Ok(ip + 1)
        } else {
            skip(code, ip, true)
        }
    }

    /// `JMPR`, `JROT` and `JROF`: jumps relative to the jump instruction.
    pub(super) fn jump(&mut self, code: &[u8], ip: usize, op: u8) -> Result<usize, Error> {
        let taken = match op {
            0x78 => self.pop()? != 0,
            0x79 => self.pop()? == 0,
            _ => true,
        };
        let offset = self.pop()?;
        if !taken {
            return Ok(ip + 1);
        }
        let target = i64::try_from(ip).map_err(|_| Error::Flow)? + i64::from(offset);
        let target = usize::try_from(target).map_err(|_| Error::Flow)?;
        if target > code.len() || offset == 0 {
            return Err(Error::Flow);
        }
        Ok(target)
    }

    /// `FDEF`: stores the function's code, up to its `ENDF`.
    pub(super) fn define_function(&mut self, code: &[u8], ip: usize) -> Result<usize, Error> {
        let number = self.pop_index()?;
        let end = definition_end(code, ip)?;
        let body: Arc<[u8]> = code.get(ip + 1..end).ok_or(Error::Flow)?.into();
        *self.functions.get_mut(number).ok_or(Error::Range)? = Some(body);
        Ok(end + 1)
    }

    /// `IDEF`: stores the code of an instruction definition, up to its `ENDF`.
    pub(super) fn define_instruction(&mut self, code: &[u8], ip: usize) -> Result<usize, Error> {
        let op = self.pop_index()?;
        if self.program == Program::Glyph {
            return Err(Error::Opcode(0x89));
        }
        let end = definition_end(code, ip)?;
        let body: Arc<[u8]> = code.get(ip + 1..end).ok_or(Error::Flow)?.into();
        *self.definitions.get_mut(op).ok_or(Error::Range)? = Some(body);
        Ok(end + 1)
    }

    /// `CALL` and `LOOPCALL`.
    pub(super) fn call(&mut self, op: u8) -> Result<(), Error> {
        let number = self.pop_index()?;
        let count = if op == 0x2A { self.pop()? } else { 1 };
        let body = self
            .functions
            .get(number)
            .and_then(Clone::clone)
            .ok_or(Error::Range)?;
        // The device-width mode turns off the spacing functions: it clears storage 24 for
        // a function with their number and first instructions.
        let spacing = self.x_grid == super::XGrid::Fine
            && matches!(number, 0 | 1 | 2 | 4 | 7 | 8)
            && (body.starts_with(&[0x01, 0xB0, 24, 0x43, 0x58])
                || body.starts_with(&[0x01, 0x18, 0xB0, 24, 0x43, 0x58]));
        let saved = self.storage.get(24).copied();
        if spacing && let Some(slot) = self.storage.get_mut(24) {
            *slot = 0;
        }
        for _ in 0..count.max(0) {
            self.nested(&body)?;
        }
        if spacing && let (Some(slot), Some(value)) = (self.storage.get_mut(24), saved) {
            *slot = value;
        }
        Ok(())
    }
}
