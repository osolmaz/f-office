//! Zones: the glyph zone with the glyph's points and four phantom points, and the twilight zone
//! of `maxp`'s twilight points (OpenType specification, "Instructing TrueType glyphs").

use crate::Error;

/// A point that an instruction moved along the x axis.
pub(crate) const TOUCHED_X: u8 = 1;
/// A point that an instruction moved along the y axis.
pub(crate) const TOUCHED_Y: u8 = 2;

/// The phantom points at the end of each glyph zone: the origin, the advance point, and the
/// two vertical ones.
pub(crate) const PHANTOMS: usize = 4;

/// The points of one zone in 26.6, each with its original and current place.
#[derive(Clone, Debug, Default)]
pub(crate) struct Zone {
    /// The scaled points before any instruction.
    pub(crate) original: Vec<(i32, i32)>,
    /// The points as the instructions move them.
    pub(crate) current: Vec<(i32, i32)>,
    /// The touched flags of each point.
    pub(crate) touched: Vec<u8>,
    /// Whether each point is on the curve.
    pub(crate) on_curve: Vec<bool>,
    /// The index of the last point of each contour.
    pub(crate) ends: Vec<usize>,
}

impl Zone {
    /// A zone of `count` points at the origin, such as the twilight zone.
    pub(crate) fn empty(count: usize) -> Self {
        Self {
            original: vec![(0, 0); count],
            current: vec![(0, 0); count],
            touched: vec![0; count],
            on_curve: vec![true; count],
            ends: Vec::new(),
        }
    }

    /// The number of points.
    pub(crate) fn len(&self) -> usize {
        self.current.len()
    }

    /// The current place of point `p`.
    pub(crate) fn current(&self, p: usize) -> Result<(i32, i32), Error> {
        self.current.get(p).copied().ok_or(Error::Range)
    }

    /// The original place of point `p`.
    pub(crate) fn original(&self, p: usize) -> Result<(i32, i32), Error> {
        self.original.get(p).copied().ok_or(Error::Range)
    }

    /// Moves point `p` by `(dx, dy)` and marks it touched along each axis with a move.
    pub(crate) fn shift(&mut self, p: usize, (dx, dy): (i32, i32), touch: u8) -> Result<(), Error> {
        let point = self.current.get_mut(p).ok_or(Error::Range)?;
        point.0 = point.0.saturating_add(dx);
        point.1 = point.1.saturating_add(dy);
        let flags = self.touched.get_mut(p).ok_or(Error::Range)?;
        *flags |= touch;
        Ok(())
    }

    /// The first and last point of contour `c`.
    pub(crate) fn contour(&self, c: usize) -> Result<(usize, usize), Error> {
        let end = *self.ends.get(c).ok_or(Error::Range)?;
        let start = match c.checked_sub(1) {
            Some(before) => self.ends.get(before).ok_or(Error::Range)? + 1,
            None => 0,
        };
        Ok((start, end))
    }
}
