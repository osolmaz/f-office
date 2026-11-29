//! The instructions that move points: `ALIGNPTS`, `UTP`, `MDAP`, `SHP`, `SHC`, `SHZ`, `SHPIX`,
//! `IP`, `MSIRP`, `ALIGNRP`, `MIAP`, `MDRP`, `MIRP` and the instructions that flip points on and
//! off the curve.

use super::Vm;
use crate::Error;
use crate::math::mul_div;
use crate::math::mul14;
use crate::zone::{PHANTOMS, TOUCHED_X, TOUCHED_Y};

/// `a - b`.
fn minus(a: (i32, i32), b: (i32, i32)) -> (i32, i32) {
    (a.0.saturating_sub(b.0), a.1.saturating_sub(b.1))
}

/// `distance` along the unit vector `v`.
fn along(v: (i32, i32), distance: i32) -> (i32, i32) {
    (mul14(distance, v.0), mul14(distance, v.1))
}

impl Vm {
    /// The instructions that move points.
    pub(super) fn moves(&mut self, op: u8) -> Result<(), Error> {
        match op {
            0x27 => self.align_points(),
            0x29 => self.untouch(),
            0x2E | 0x2F => self.move_direct_absolute(op == 0x2F),
            0x32..=0x37 => self.shift(op),
            0x38 => self.shift_pixels(),
            0x39 => self.interpolate(),
            0x3A | 0x3B => self.move_stack_indirect(op == 0x3B),
            0x3C => self.align_to_reference(),
            0x3E | 0x3F => self.move_indirect_absolute(op == 0x3F),
            0x80..=0x82 => self.flip(op),
            0xC0..=0xDF => self.move_direct_relative(op),
            _ => self.move_indirect_relative(op),
        }
    }

    /// Pops as many point numbers as the loop variable says, none for a loop of zero, and sets
    /// the loop back to 1.
    fn pop_loop(&mut self) -> Result<Vec<usize>, Error> {
        let count = self.gs.loop_count.max(0);
        self.gs.loop_count = 1;
        (0..count).map(|_| self.pop_index()).collect()
    }

    /// `ALIGNPTS`: moves p1 (zp0) and p2 (zp1, popped first) halfway to each other.
    fn align_points(&mut self) -> Result<(), Error> {
        let p2 = self.pop_index()?;
        let p1 = self.pop_index()?;
        let gap = self.project(minus(
            self.zone(1)?.current(p2)?,
            self.zone(0)?.current(p1)?,
        ));
        self.move_point(0, p1, gap / 2)?;
        self.move_point(1, p2, -(gap / 2))
    }

    /// `UTP`: marks point p (zp0) untouched along each axis that the freedom vector has a part in.
    fn untouch(&mut self) -> Result<(), Error> {
        let p = self.pop_index()?;
        let mut clear = 0;
        if self.gs.freedom.0 != 0 {
            clear |= TOUCHED_X;
        }
        if self.gs.freedom.1 != 0 {
            clear |= TOUCHED_Y;
        }
        let flags = self.zone_mut(0)?.touched.get_mut(p).ok_or(Error::Range)?;
        *flags &= !clear;
        Ok(())
    }

    /// `MDAP`: touches point p (zp0), first rounding it when `round`, and makes it rp0 and rp1.
    fn move_direct_absolute(&mut self, round: bool) -> Result<(), Error> {
        let p = self.pop_index()?;
        let distance = if round {
            let now = self.project(self.zone(0)?.current(p)?);
            self.round(now).saturating_sub(now)
        } else {
            0
        };
        self.move_point(0, p, distance)?;
        self.gs.rp[0] = p;
        self.gs.rp[1] = p;
        Ok(())
    }

    /// The reference point of `SHP`, `SHC` and `SHZ`: rp1 (zp0) when `a`, else rp2 (zp1). Gives
    /// its zone pointer, its number and how far it has moved along the projection vector.
    fn reference(&self, a: bool) -> Result<(usize, usize, i32), Error> {
        let (z, p) = if a {
            (0, self.gs.rp[1])
        } else {
            (1, self.gs.rp[2])
        };
        let zone = self.zone(z)?;
        let moved = self.project(minus(zone.current(p)?, zone.original(p)?));
        Ok((z, p, moved))
    }

    /// `SHP`, `SHC` and `SHZ`: shifts points by as much as the reference point has moved.
    fn shift(&mut self, op: u8) -> Result<(), Error> {
        let (z, reference, distance) = self.reference(op & 1 == 1)?;
        match op {
            0x32 | 0x33 => {
                for p in self.pop_loop()? {
                    self.move_point(2, p, distance)?;
                }
                Ok(())
            }
            0x34 | 0x35 => self.shift_contour(z, reference, distance),
            _ => self.shift_zone(z, reference, distance),
        }
    }

    /// `SHC`: shifts the points of contour c (zp2), except the reference point.
    fn shift_contour(&mut self, z: usize, reference: usize, distance: i32) -> Result<(), Error> {
        let c = self.pop_index()?;
        let (start, end) = self.zone(2)?.contour(c)?;
        let same = self.gs.zp.get(z) == self.gs.zp.get(2);
        (start..=end)
            .filter(|&p| !(same && p == reference))
            .try_for_each(|p| self.move_point(2, p, distance))
    }

    /// `SHZ`: shifts the points of zone e, except the reference point and the phantom points.
    fn shift_zone(&mut self, z: usize, reference: usize, distance: i32) -> Result<(), Error> {
        let e = self.pop_index()?;
        let zone = self.zones.get(e).ok_or(Error::Range)?;
        let count = if e == 1 {
            zone.len().saturating_sub(PHANTOMS)
        } else {
            zone.len()
        };
        let same = self.gs.zp.get(z) == Some(&e);
        let saved = std::mem::replace(&mut self.gs.zp[2], e);
        let result = (0..count)
            .filter(|&p| !(same && p == reference))
            .try_for_each(|p| self.move_point(2, p, distance));
        self.gs.zp[2] = saved;
        result
    }

    /// `SHPIX`: moves points (zp2) by a distance along the freedom vector.
    fn shift_pixels(&mut self) -> Result<(), Error> {
        let amount = self.pop()?;
        let step = along(self.gs.freedom, amount);
        for p in self.pop_loop()? {
            // The device-width mode keeps the shifts of the glyph's own program and leaves out
            // those inside a function, as it does the deltas.
            if self.depth > 0 && self.leaves_out_in_device_width(2, p) {
                continue;
            }
            self.shift_point(2, p, step)?;
        }
        Ok(())
    }

    /// `IP`: moves points (zp2) so that they keep their original share of the distance from rp1
    /// (zp0) to rp2 (zp1).
    fn interpolate(&mut self) -> Result<(), Error> {
        let (r1, r2) = (self.gs.rp[1], self.gs.rp[2]);
        let (o1, c1) = (self.zone(0)?.original(r1)?, self.zone(0)?.current(r1)?);
        let (o2, c2) = (self.zone(1)?.original(r2)?, self.zone(1)?.current(r2)?);
        let original_range = self.dual_project(minus(o2, o1));
        let current_range = self.project(minus(c2, c1));
        for p in self.pop_loop()? {
            let original = self.dual_project(minus(self.zone(2)?.original(p)?, o1));
            let now = self.project(minus(self.zone(2)?.current(p)?, c1));
            let target = if original_range == 0 {
                original
            } else {
                mul_div(original, current_range, original_range)
            };
            self.move_point(2, p, target.saturating_sub(now))?;
        }
        Ok(())
    }

    /// Places point p of the twilight zone `distance` from rp0 (zp0) along the freedom vector,
    /// on both outlines, before a relative move of it.
    fn place_in_twilight(&mut self, p: usize, distance: i32) -> Result<(), Error> {
        let origin = self.zone(0)?.original(self.gs.rp[0])?;
        let step = along(self.gs.freedom, distance);
        let place = (
            origin.0.saturating_add(step.0),
            origin.1.saturating_add(step.1),
        );
        let zone = self.zone_mut(1)?;
        *zone.original.get_mut(p).ok_or(Error::Range)? = place;
        *zone.current.get_mut(p).ok_or(Error::Range)? = place;
        Ok(())
    }

    /// The distance of point p (zp1) from rp0 (zp0) along the projection vector, on the original
    /// outline (along the dual vector) and on the current one.
    fn distances(&self, p: usize) -> Result<(i32, i32), Error> {
        let r = self.gs.rp[0];
        let (from, to) = (self.zone(0)?, self.zone(1)?);
        let original = self.dual_project(minus(to.original(p)?, from.original(r)?));
        let now = self.project(minus(to.current(p)?, from.current(r)?));
        Ok((original, now))
    }

    /// `MSIRP`: moves point p (zp1) to a distance from rp0 (zp0) that the stack gives.
    fn move_stack_indirect(&mut self, set_rp0: bool) -> Result<(), Error> {
        let distance = self.pop()?;
        let p = self.pop_index()?;
        if self.in_twilight(1) {
            self.place_in_twilight(p, distance)?;
        }
        let (original, now) = self.distances(p)?;
        // On the fine grid, `MSIRP` keeps the outline's distance when the given one is
        // farther from it than the control value cut-in.
        let far = distance.saturating_sub(original).abs() > self.cut_in();
        let distance = if self.fine_x() && original != 0 && far {
            original
        } else {
            distance
        };
        self.move_point(1, p, distance.saturating_sub(now))?;
        self.finish_relative(p, set_rp0);
        Ok(())
    }

    /// Sets the reference points after a relative move of point p: rp1 to rp0, rp2 to p and,
    /// when `set_rp0`, rp0 to p.
    fn finish_relative(&mut self, p: usize, set_rp0: bool) {
        self.gs.rp[1] = self.gs.rp[0];
        self.gs.rp[2] = p;
        if set_rp0 {
            self.gs.rp[0] = p;
        }
    }

    /// `ALIGNRP`: moves points (zp1) to the place of rp0 (zp0) along the projection vector.
    fn align_to_reference(&mut self) -> Result<(), Error> {
        let reference = self.zone(0)?.current(self.gs.rp[0])?;
        for p in self.pop_loop()? {
            let gap = self.project(minus(self.zone(1)?.current(p)?, reference));
            self.move_point(1, p, gap.saturating_neg())?;
        }
        Ok(())
    }

    /// `MIAP`: moves point p (zp0) to the place that a control value gives, rounded when
    /// `round` unless the control value is farther than the cut-in from the point, and makes
    /// it rp0 and rp1.
    fn move_indirect_absolute(&mut self, round: bool) -> Result<(), Error> {
        let n = self.pop_index()?;
        let p = self.pop_index()?;
        let mut target = *self.cvt.get(n).ok_or(Error::Range)?;
        if self.in_twilight(0) {
            let place = along(self.gs.freedom, target);
            let zone = self.zone_mut(0)?;
            *zone.original.get_mut(p).ok_or(Error::Range)? = place;
            *zone.current.get_mut(p).ok_or(Error::Range)? = place;
        }
        let now = self.project(self.zone(0)?.current(p)?);
        if round {
            if target.saturating_sub(now).abs() > self.cut_in() {
                target = now;
            }
            target = self.round(target);
        }
        self.move_point(0, p, target.saturating_sub(now))?;
        self.gs.rp[0] = p;
        self.gs.rp[1] = p;
        Ok(())
    }

    /// A distance `d` replaced by the single width when it is within the single width cut-in.
    fn single_width(&self, d: i32) -> i32 {
        let width = self.gs.single_width;
        if d.saturating_abs().saturating_sub(width).abs() < self.gs.single_width_cut_in {
            if d >= 0 { width } else { -width }
        } else {
            d
        }
    }

    /// `distance` kept at least the minimum distance from zero, on the side of `original`.
    fn keep_minimum(&self, original: i32, distance: i32) -> i32 {
        let least = if self.fine_x() {
            self.gs.min_distance / 2
        } else {
            self.gs.min_distance
        };
        if original >= 0 {
            distance.max(least)
        } else {
            distance.min(-least)
        }
    }

    /// `MDRP`: moves point p (zp1) to its original distance from rp0 (zp0).
    fn move_direct_relative(&mut self, op: u8) -> Result<(), Error> {
        let p = self.pop_index()?;
        let (original, now) = self.distances(p)?;
        let original = self.single_width(original);
        let mut target = if op & 4 != 0 {
            self.round(original)
        } else {
            original
        };
        if op & 8 != 0 {
            target = self.keep_minimum(original, target);
        }
        self.move_point(1, p, target.saturating_sub(now))?;
        self.finish_relative(p, op & 0x10 != 0);
        Ok(())
    }

    /// `MIRP`: moves point p (zp1) to a control value's distance from rp0 (zp0).
    fn move_indirect_relative(&mut self, op: u8) -> Result<(), Error> {
        let n = self.pop_index()?;
        let p = self.pop_index()?;
        let mut target = self.single_width(*self.cvt.get(n).ok_or(Error::Range)?);
        if self.in_twilight(1) {
            self.place_in_twilight(p, target)?;
        }
        let (original, now) = self.distances(p)?;
        if self.gs.auto_flip && (original ^ target) < 0 {
            target = target.saturating_neg();
        }
        target = self.cut_in_and_round(op & 4 != 0, original, target);
        if op & 8 != 0 {
            target = self.keep_minimum(original, target);
        }
        self.move_point(1, p, target.saturating_sub(now))?;
        self.finish_relative(p, op & 0x10 != 0);
        Ok(())
    }

    /// The distance of a rounded `MIRP`: the original distance in place of a control value
    /// farther than the cut-in from it, then rounded. An unrounded `MIRP` keeps the control
    /// value.
    fn cut_in_and_round(&self, round: bool, original: i32, target: i32) -> i32 {
        let far = target.saturating_sub(original).abs() > self.cut_in();
        if !round {
            return if self.fine_x() && far {
                original
            } else {
                target
            };
        }
        self.round(if far { original } else { target })
    }

    /// `FLIPPT`, `FLIPRGON` and `FLIPRGOFF` on points of zp0.
    fn flip(&mut self, op: u8) -> Result<(), Error> {
        if op == 0x80 {
            for p in self.pop_loop()? {
                let on = self.zone_mut(0)?.on_curve.get_mut(p).ok_or(Error::Range)?;
                *on = !*on;
            }
            return Ok(());
        }
        let high = self.pop_index()?;
        let low = self.pop_index()?;
        let zone = self.zone_mut(0)?;
        for p in low..=high {
            *zone.on_curve.get_mut(p).ok_or(Error::Range)? = op == 0x81;
        }
        Ok(())
    }
}
