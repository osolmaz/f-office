//! `IUP`: interpolates the untouched points of each contour between its touched points.

use super::Vm;
use crate::Error;
use crate::math::mul_div;
use crate::zone::{TOUCHED_X, TOUCHED_Y, Zone};

/// One axis of a zone: reads and writes x or y.
#[derive(Clone, Copy)]
struct Axis {
    x: bool,
}

impl Axis {
    fn get(self, p: (i32, i32)) -> i32 {
        if self.x { p.0 } else { p.1 }
    }

    fn set(self, p: &mut (i32, i32), v: i32) {
        if self.x {
            p.0 = v;
        } else {
            p.1 = v;
        }
    }
}

impl Vm {
    /// `IUP[y]` (0x30) and `IUP[x]` (0x31) on the zone of zp2.
    pub(super) fn interpolate_untouched(&mut self, op: u8) -> Result<(), Error> {
        let x = op == 0x31;
        let flag = if x { TOUCHED_X } else { TOUCHED_Y };
        let zone = self.zone_mut(2)?;
        for c in 0..zone.ends.len() {
            let (start, end) = zone.contour(c)?;
            interpolate_contour(zone, (start, end), flag, Axis { x })?;
        }
        Ok(())
    }
}

/// Interpolates the untouched points of the contour from `start` to `end`.
fn interpolate_contour(
    zone: &mut Zone,
    (start, end): (usize, usize),
    flag: u8,
    axis: Axis,
) -> Result<(), Error> {
    let touched: Vec<usize> = (start..=end)
        .filter(|&p| zone.touched.get(p).is_some_and(|f| f & flag != 0))
        .collect();
    let (Some(&first), Some(&last)) = (touched.first(), touched.last()) else {
        return Ok(());
    };
    if touched.len() == 1 {
        let shift = axis.get(zone.current(first)?) - axis.get(zone.original(first)?);
        for p in (start..=end).filter(|&p| p != first) {
            let point = zone.current.get_mut(p).ok_or(Error::Range)?;
            let original = axis.get(*zone.original.get(p).ok_or(Error::Range)?);
            axis.set(point, original + shift);
        }
        return Ok(());
    }
    for pair in touched.windows(2) {
        if let [a, b] = *pair {
            interpolate_run(zone, (a, b), (a + 1..b).collect(), axis)?;
        }
    }
    let wrapped: Vec<usize> = (last + 1..=end).chain(start..first).collect();
    interpolate_run(zone, (last, first), wrapped, axis)
}

/// Moves the untouched points `run` between the touched points `a` and `b`: a point that lay
/// between them goes to the same share of the way between their new places, and a point
/// outside moves with the nearer of the two.
fn interpolate_run(
    zone: &mut Zone,
    (a, b): (usize, usize),
    run: Vec<usize>,
    axis: Axis,
) -> Result<(), Error> {
    let (oa, ob) = (axis.get(zone.original(a)?), axis.get(zone.original(b)?));
    let (ca, cb) = (axis.get(zone.current(a)?), axis.get(zone.current(b)?));
    let ((o1, c1), (o2, c2)) = if oa <= ob {
        ((oa, ca), (ob, cb))
    } else {
        ((ob, cb), (oa, ca))
    };
    for p in run {
        let original = axis.get(zone.original(p)?);
        let value = if original <= o1 {
            original + c1 - o1
        } else if original >= o2 {
            original + c2 - o2
        } else {
            c1 + mul_div(original - o1, c2 - c1, o2 - o1)
        };
        axis.set(zone.current.get_mut(p).ok_or(Error::Range)?, value);
    }
    Ok(())
}
