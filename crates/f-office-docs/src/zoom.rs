//! The zoom: fixed steps, and the zooms that fit a page into the viewport.

use crate::places::{GAP, PIXELS_PER_POINT};

/// The zoom steps, 1 for 100%, from the smallest to the largest. Zooming in or out goes to the
/// next step, and every zoom stays within [`SMALLEST`] and the last.
pub const STEPS: [f64; 13] = [
    0.5, 0.67, 0.75, 0.9, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0,
];

/// The smallest zoom, below the first step, which a fitted zoom and a pinch reach, so that a
/// page fits a phone's width.
pub const SMALLEST: f64 = 0.25;

/// How the zoom is chosen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zoom {
    /// A fixed zoom, 1 for 100%.
    Fixed(f64),
    /// The widest page fills the viewport's width, less a gap on each side.
    FitWidth,
    /// The largest page, as wide as the widest page and as high as the highest, fits whole into
    /// the viewport, less a gap on each side.
    FitPage,
}

impl Default for Zoom {
    fn default() -> Self {
        Self::Fixed(1.0)
    }
}

impl Zoom {
    /// The zoom factor in a viewport of `viewport` CSS pixels, for pages whose widest is
    /// `largest.0` points wide and whose highest is `largest.1` points high.
    pub(crate) fn factor(self, viewport: (f64, f64), largest: (f64, f64)) -> f64 {
        let fit = |room: f64, length: f64| (room - 2.0 * GAP) / (length * PIXELS_PER_POINT);
        let factor = match self {
            Self::Fixed(factor) => factor,
            Self::FitWidth => fit(viewport.0, largest.0),
            Self::FitPage => fit(viewport.0, largest.0).min(fit(viewport.1, largest.1)),
        };
        let clamped = factor.clamp(SMALLEST, STEPS.last().copied().unwrap_or(factor));
        if clamped.is_finite() { clamped } else { 1.0 }
    }
}

/// The next step above `factor`, or the largest step.
pub(crate) fn step_in(factor: f64) -> f64 {
    let above = STEPS.iter().find(|step| **step > factor + f64::EPSILON);
    above.or(STEPS.last()).copied().unwrap_or(factor)
}

/// The next step below `factor`, or `factor` itself below the smallest step.
pub(crate) fn step_out(factor: f64) -> f64 {
    let below = STEPS
        .iter()
        .rev()
        .find(|step| **step < factor - f64::EPSILON);
    below
        .copied()
        .unwrap_or(factor.min(STEPS.first().copied().unwrap_or(factor)))
}

#[cfg(test)]
mod tests {
    use super::{GAP, PIXELS_PER_POINT, SMALLEST, STEPS, Zoom, step_in, step_out};

    #[test]
    fn steps_in_and_out_from_a_step_or_between_steps() {
        assert_eq!(step_in(1.0), 1.1);
        assert_eq!(step_out(1.0), 0.9);
        assert_eq!(step_in(1.05), 1.1);
        assert_eq!(step_out(1.05), 1.0);
        assert_eq!(step_in(4.0), 4.0);
        assert_eq!(step_out(0.5), 0.5);
        assert!(STEPS.windows(2).all(|pair| pair.first() < pair.last()));
    }

    #[test]
    fn stays_below_the_first_step_on_a_step_out_and_steps_in_to_it() {
        assert_eq!(step_out(0.4), 0.4);
        assert_eq!(step_in(0.4), 0.5);
    }

    #[test]
    fn fits_the_widest_page_or_the_whole_largest_page() {
        // A page of 600 by 800 points is 800 by about 1,067 CSS pixels at 100%.
        let viewport = (800.0 + 2.0 * GAP, 600.0 + 2.0 * GAP);
        let largest = (600.0, 800.0);
        assert!((Zoom::FitWidth.factor(viewport, largest) - 1.0).abs() < 1e-12);
        let page = Zoom::FitPage.factor(viewport, largest);
        assert!((page - 600.0 / (800.0 * PIXELS_PER_POINT)).abs() < 1e-12);
        assert_eq!(Zoom::Fixed(1.25).factor(viewport, largest), 1.25);
    }

    #[test]
    fn keeps_a_fitted_zoom_within_its_bounds() {
        let tiny = (10.0, 10.0);
        assert_eq!(Zoom::FitWidth.factor(tiny, (600.0, 800.0)), SMALLEST);
        assert_eq!(Zoom::Fixed(0.1).factor(tiny, (600.0, 800.0)), SMALLEST);
        // A Letter page fits a phone's 390 pixels below the first step.
        let phone = Zoom::FitWidth.factor((390.0, 844.0), (612.0, 792.0));
        assert!((phone - (390.0 - 2.0 * GAP) / (612.0 * PIXELS_PER_POINT)).abs() < 1e-12);
        assert!(phone < 0.5);
        let huge = (100_000.0, 100_000.0);
        assert_eq!(Zoom::FitPage.factor(huge, (600.0, 800.0)), 4.0);
        assert_eq!(Zoom::FitWidth.factor(huge, (0.0, 0.0)), 4.0);
    }
}
