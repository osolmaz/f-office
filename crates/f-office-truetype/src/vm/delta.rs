//! `DELTAP1` to `DELTAP3` and `DELTAC1` to `DELTAC3`: exceptions at one size each.

use super::Vm;
use crate::Error;

impl Vm {
    /// The delta instructions.
    pub(super) fn delta(&mut self, op: u8) -> Result<(), Error> {
        let (range, points) = match op {
            0x5D => (0, true),
            0x71 => (16, true),
            0x72 => (32, true),
            0x73 => (0, false),
            0x74 => (16, false),
            _ => (32, false),
        };
        let count = self.pop()?;
        for _ in 0..count.max(0) {
            let target = self.pop_index()?;
            let arg = self.pop()?;
            let Some(amount) = self.delta_amount(arg, range) else {
                continue;
            };
            if points && self.leaves_out_in_device_width(0, target) {
                continue;
            }
            if points {
                self.move_point(0, target, amount)?;
            } else {
                let value = self.cvt.get_mut(target).ok_or(Error::Range)?;
                *value = value.saturating_add(amount);
            }
        }
        Ok(())
    }

    /// The move of an exception `arg` of a delta instruction whose sizes start `range` pixels
    /// per em above the delta base, or `None` at other sizes.
    fn delta_amount(&self, arg: i32, range: i32) -> Option<i32> {
        let ppem = self.gs.delta_base + range + ((arg >> 4) & 15);
        if ppem != self.ppem {
            return None;
        }
        let steps = (arg & 15) - 8;
        let steps = if steps >= 0 { steps + 1 } else { steps };
        Some((steps * 64) >> self.gs.delta_shift.clamp(0, 6))
    }
}
