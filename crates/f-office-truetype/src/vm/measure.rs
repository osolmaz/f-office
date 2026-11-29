//! `GC`, `SCFS`, `MD`, `MPPEM` and `MPS`.

use super::Vm;
use crate::Error;

impl Vm {
    /// `GC`, `SCFS`, `MD`, `MPPEM` and `MPS`.
    pub(super) fn measure(&mut self, op: u8) -> Result<(), Error> {
        match op {
            0x46 | 0x47 => {
                let p = self.pop_index()?;
                let value = if op == 0x47 {
                    self.dual_project(self.zone(2)?.original(p)?)
                } else {
                    self.project(self.zone(2)?.current(p)?)
                };
                self.push(value)
            }
            0x48 => {
                let value = self.pop()?;
                let p = self.pop_index()?;
                let now = self.project(self.zone(2)?.current(p)?);
                self.move_point(2, p, value.saturating_sub(now))?;
                if self.in_twilight(2) {
                    let zone = self.zone_mut(2)?;
                    let current = zone.current(p)?;
                    *zone.original.get_mut(p).ok_or(Error::Range)? = current;
                }
                Ok(())
            }
            0x49 | 0x4A => self.measure_distance(op == 0x4A),
            0x4B => self.push(self.ppem),
            _ => self.push(self.ppem.saturating_mul(64)),
        }
    }

    /// `MD`: the distance from point p1 (zp1, popped first) to point p2 (zp0), on the current
    /// outline or, when `original`, on the original outline along the dual vector. The
    /// specification does not give the sign; Word's device widths of Times New Roman do.
    fn measure_distance(&mut self, original: bool) -> Result<(), Error> {
        let p1 = self.pop_index()?;
        let p2 = self.pop_index()?;
        let distance = if original {
            let (a, b) = (self.zone(1)?.original(p1)?, self.zone(0)?.original(p2)?);
            self.dual_project((b.0.saturating_sub(a.0), b.1.saturating_sub(a.1)))
        } else {
            let (a, b) = (self.zone(1)?.current(p1)?, self.zone(0)?.current(p2)?);
            self.project((b.0.saturating_sub(a.0), b.1.saturating_sub(a.1)))
        };
        self.push(distance)
    }
}
