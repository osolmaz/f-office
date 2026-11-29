//! Stack management, storage and control values, comparisons, logic and arithmetic.

use super::Vm;
use crate::Error;
use crate::math::{mul_div, mul_div_trunc, saturate};

impl Vm {
    /// `DUP`, `POP`, `CLEAR`, `SWAP`, `DEPTH`, `CINDEX`, `MINDEX` and `ROLL`.
    pub(super) fn stack_op(&mut self, op: u8) -> Result<(), Error> {
        match op {
            0x20 => {
                let v = *self.stack.last().ok_or(Error::Stack)?;
                self.push(v)
            }
            0x21 => self.pop().map(|_| ()),
            0x22 => {
                self.stack.clear();
                Ok(())
            }
            0x23 => {
                let a = self.pop()?;
                let b = self.pop()?;
                self.push(a)?;
                self.push(b)
            }
            0x24 => {
                let depth = i32::try_from(self.stack.len()).map_err(|_| Error::Stack)?;
                self.push(depth)
            }
            0x25 | 0x26 => self.index(op == 0x26),
            _ => {
                let a = self.pop()?;
                let b = self.pop()?;
                let c = self.pop()?;
                self.push(b)?;
                self.push(a)?;
                self.push(c)
            }
        }
    }

    /// `CINDEX` copies, and `MINDEX` moves, the k-th value (1 is the top) to the top.
    fn index(&mut self, take: bool) -> Result<(), Error> {
        let k = self.pop_index()?;
        let at = self
            .stack
            .len()
            .checked_sub(k)
            .filter(|_| k > 0)
            .ok_or(Error::Stack)?;
        let value = if take {
            self.stack.remove(at)
        } else {
            *self.stack.get(at).ok_or(Error::Stack)?
        };
        self.push(value)
    }

    /// `WS`, `RS`, `WCVTP`, `RCVT` and `WCVTF`.
    pub(super) fn storage_op(&mut self, op: u8) -> Result<(), Error> {
        match op {
            0x42 => {
                let value = self.pop()?;
                let at = self.pop_index()?;
                *self.storage.get_mut(at).ok_or(Error::Range)? = value;
                Ok(())
            }
            0x43 => {
                let at = self.pop_index()?;
                let value = *self.storage.get(at).ok_or(Error::Range)?;
                self.push(value)
            }
            0x44 | 0x70 => {
                let value = self.pop()?;
                let value = if op == 0x70 { self.scale(value) } else { value };
                let at = self.pop_index()?;
                *self.cvt.get_mut(at).ok_or(Error::Range)? = value;
                Ok(())
            }
            _ => {
                let at = self.pop_index()?;
                let value = *self.cvt.get(at).ok_or(Error::Range)?;
                self.push(value)
            }
        }
    }

    /// The comparisons, `ODD`, `EVEN`, the logic, the arithmetic, `ROUND` and `NROUND`.
    pub(super) fn arithmetic(&mut self, op: u8) -> Result<(), Error> {
        match op {
            0x56 | 0x57 | 0x5C | 0x64..=0x6F => self.unary(op),
            _ => self.binary(op),
        }
    }

    /// The instructions that pop one value and push one.
    fn unary(&mut self, op: u8) -> Result<(), Error> {
        let a = self.pop()?;
        let value = match op {
            0x56 => i32::from((self.round(a) >> 6) & 1 == 1),
            0x57 => i32::from((self.round(a) >> 6) & 1 == 0),
            0x5C => i32::from(a == 0),
            0x64 => a.saturating_abs(),
            0x65 => a.saturating_neg(),
            0x66 => a & !63,
            0x67 => a.saturating_add(63) & !63,
            0x68..=0x6B => self.round(a),
            _ => a,
        };
        self.push(value)
    }

    /// The instructions that pop two values, b (the top) and a, and push one.
    fn binary(&mut self, op: u8) -> Result<(), Error> {
        let b = self.pop()?;
        let a = self.pop()?;
        let value = match op {
            0x50 => i32::from(a < b),
            0x51 => i32::from(a <= b),
            0x52 => i32::from(a > b),
            0x53 => i32::from(a >= b),
            0x54 => i32::from(a == b),
            0x55 => i32::from(a != b),
            0x5A => i32::from(a != 0 && b != 0),
            0x5B => i32::from(a != 0 || b != 0),
            0x60 => a.saturating_add(b),
            0x61 => a.saturating_sub(b),
            0x62 if b == 0 => return Err(Error::Arithmetic),
            0x62 => mul_div_trunc(a, 64, b),
            0x63 => mul_div(a, b, 64),
            0x8B => a.max(b),
            _ => a.min(b),
        };
        self.push(saturate(i64::from(value)))
    }
}
