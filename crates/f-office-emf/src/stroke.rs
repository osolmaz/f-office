//! Lines and curves as filled outlines, through the strokes of `f_office_paint::stroke`.
//!
//! The player keeps its points as floats in display list units; here they become whole units,
//! and a curve is cut on the page, after the transform, which keeps a Bézier curve's form.

use crate::geometry::Point;
use crate::map::{units, units_f64};
use f_office_paint::stroke::StrokeCap;
use f_office_paint::{self as paint, PathCommand, stroke};
use f_office_units::Length;

/// Upper bound on dashes per polyline to guard against broken files with tiny patterns.
const MAX_DASHES: usize = 16_384;

/// A point in display list units; `None` for a place beyond the range of a length.
pub(crate) fn point(Point { x, y }: Point) -> Option<paint::Point> {
    Some(paint::Point {
        x: Length::from_units(units(x)?),
        y: Length::from_units(units(y)?),
    })
}

/// The outlines of a line through `points`, `half` thick on each side, shaped at open ends by
/// `cap` (closed figures keep [`stroke::line_pieces`] for sharp corners); `None` for a place or
/// a thickness beyond the range of a length.
pub(crate) fn line(
    points: &[Point],
    half: f64,
    cap: StrokeCap,
    closed: bool,
) -> Option<Vec<PathCommand>> {
    let points: Vec<paint::Point> = points.iter().copied().map(point).collect::<Option<_>>()?;
    let half_len = Length::from_units(units(half)?);
    if closed {
        return Some(stroke::line_pieces(&points, half_len));
    }
    match cap {
        StrokeCap::Square => Some(stroke::line_pieces(&points, half_len)),
        StrokeCap::Round => {
            if points.len() < 2 {
                return Some(Vec::new());
            }
            Some(stroke::round_line(&points, half_len))
        }
        StrokeCap::Flat => {
            let mut out = Vec::new();
            let mut drawn = 0_usize;
            let mut last_end = None;
            for pair in points.windows(2) {
                if let [a, b] = pair
                    && let Some(quad) = stroke::band(*a, *b, half_len)
                {
                    if drawn > 0
                        && let Some(joint) = last_end
                    {
                        out.extend(stroke::disc(joint, half_len));
                    }
                    out.extend(quad);
                    last_end = Some(*b);
                    drawn += 1;
                }
            }
            Some(out)
        }
    }
}

/// The outlines of a dashed line through `points`, `half` thick on each side, using `pattern` in
/// display list units and `cap` for dash ends; falls back to solid [`line()`] when the pattern
/// exceeds [`MAX_DASHES`] or has no positive period.
pub(crate) fn dashed_line(
    points: &[Point],
    half: f64,
    pattern: &[f64],
    cap: StrokeCap,
) -> Option<Vec<PathCommand>> {
    let pts: Vec<paint::Point> = points.iter().copied().map(point).collect::<Option<_>>()?;
    let half_len = Length::from_units(units(half)?);
    let lengths: Option<Vec<Length>> = pattern
        .iter()
        .map(|&v| units(v.max(0.0)).map(Length::from_units))
        .collect();
    if let Some(lengths) = lengths
        && let Some(cmds) = stroke::dashes(&pts, half_len, &lengths, cap, MAX_DASHES)
    {
        return Some(cmds);
    }
    Some(stroke::line_pieces(&pts, half_len))
}

/// The points of a cubic Bézier curve after its start, with its controls on the page, in the
/// straight pieces of `f_office_paint::stroke`; `None` for a control beyond the range of a
/// length.
pub(crate) fn cubic(controls: [Point; 4]) -> Option<Vec<Point>> {
    let [a, b, c, d] = controls.map(point);
    let points = stroke::cubic_points([a?, b?, c?, d?])
        .into_iter()
        .map(|p| Point::new(units_f64(p.x), units_f64(p.y)))
        .collect();
    Some(points)
}
