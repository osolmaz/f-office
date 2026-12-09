//! The shapes of a print with markup whose balloons have round corners
//! (`BalloonShape::Round`): each balloon's box, and the dotted connector from its anchor in the
//! text to it.

use f_office_paint::stroke::{self, StrokeCap};
use f_office_paint::{FillRule, Item, PathCommand, PathItem, Point, Rgb};
use f_office_units::{Length, div_round};

use super::{AnchorLine, Transform};
use crate::params::{
    CONNECTOR_DOT, CONNECTOR_DROP, CONNECTOR_ELBOW, CONNECTOR_STEP, ROUND_BALLOON_LINE,
    ROUND_BALLOON_LINE_STEPS_PER_INCH, ROUND_BALLOON_RADIUS,
};

/// The lengths of a page's round balloons that the paper holds, on the page: the width of a
/// balloon's line, and the side of each square of a connector and the step from one to the
/// next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RoundSizes {
    /// The width of a balloon's line.
    line: Length,
    /// The side of a connector's square.
    dot: Length,
    /// The distance from one square of a connector to the next.
    step: Length,
}

impl RoundSizes {
    /// The sizes on a page that the paper holds by `t`. The line is a whole number of steps of
    /// `ROUND_BALLOON_LINE_STEPS_PER_INCH` wide on the paper, the nearest to its width on the
    /// page at the page's scale; the squares keep their sizes on the paper.
    pub(super) fn of(t: Transform) -> Self {
        let (numerator, denominator) = t.scale;
        let steps = div_round(ROUND_BALLOON_LINE * numerator, denominator.max(1));
        let paper = Length::from_units(div_round(
            steps * Length::UNITS_PER_INCH,
            ROUND_BALLOON_LINE_STEPS_PER_INCH,
        ));
        Self {
            line: t.page_len(paper),
            dot: t.page_len(CONNECTOR_DOT),
            step: t.page_len(CONNECTOR_STEP),
        }
    }
}

/// The fill and the line of a round balloon whose line's middle runs around `edges` (left, top,
/// right and bottom), in the colors `fill` and `color`: the fill inside the middle of the line,
/// and the line as the ring between the box grown and shrunk by half its width, with corners
/// about the same centers.
pub(super) fn balloon(
    (left, top, right, bottom): (Length, Length, Length, Length),
    sizes: RoundSizes,
    (fill, color): (Rgb, Rgb),
) -> [Item; 2] {
    let half = sizes.line.div_round(2);
    let mut ring = rounded(
        (left - half, top - half, right + half, bottom + half),
        ROUND_BALLOON_RADIUS + half,
    )
    .to_vec();
    ring.extend(rounded(
        (left + half, top + half, right - half, bottom - half),
        ROUND_BALLOON_RADIUS - half,
    ));
    [
        Item::Path(PathItem {
            commands: rounded((left, top, right, bottom), ROUND_BALLOON_RADIUS).to_vec(),
            color: fill,
            fill_rule: FillRule::NonZero,
        }),
        Item::Path(PathItem {
            commands: ring,
            color,
            fill_rule: FillRule::EvenOdd,
        }),
    ]
}

/// The dotted connector of a round balloon whose line's middle has its top left corner at
/// `corner`, beside a text column whose right edge is `right`, in the color `color`: from the
/// balloon's left edge `CONNECTOR_DROP` below the corner to `CONNECTOR_ELBOW` right of the text
/// column at the bottom of the anchor's line, and from there along that bottom to the anchor;
/// for an anchor that has no place on its line, from the balloon to the middle of the line.
/// Each part starts its squares at its end nearer the balloon.
pub(super) fn connector(
    right: Length,
    corner: Point,
    anchor: AnchorLine,
    sizes: RoundSizes,
    color: Rgb,
) -> Vec<Item> {
    let level = match anchor.at {
        Some(_) => anchor.bottom,
        None => anchor.top + (anchor.bottom - anchor.top).div_round(2),
    };
    let elbow = Point {
        x: right + CONNECTOR_ELBOW,
        y: level,
    };
    let start = Point {
        x: corner.x,
        y: corner.y + CONNECTOR_DROP,
    };
    let end = anchor.at.map(|x| Point { x, y: level });
    [Some((start, elbow)), end.map(|end| (elbow, end))]
        .into_iter()
        .flatten()
        .filter_map(|(from, to)| dotted(from, to, sizes, color))
        .collect()
}

/// The squares of a dotted line from `from` to `to`, each `sizes.dot` wide and long along the
/// line, from a square at `from` and one every `sizes.step`; the last one ends at `to` where
/// the line ends inside it.
fn dotted(from: Point, to: Point, sizes: RoundSizes, color: Rgb) -> Option<Item> {
    let gap = sizes.step - sizes.dot;
    // The line is no longer than its two sides together, so this many squares hold it.
    let (across, down) = (to.x - from.x, to.y - from.y);
    let reach = across.max(-across) + down.max(-down);
    let count = usize::try_from(reach.units() / sizes.step.units().max(1)).ok()? + 2;
    let commands = stroke::dashes(
        &[from, to],
        sizes.dot.div_round(2),
        &[sizes.dot, gap],
        StrokeCap::Flat,
        count,
    )?;
    Some(Item::Path(PathItem {
        commands,
        color,
        fill_rule: FillRule::NonZero,
    }))
}

/// The outline of a rectangle (left, top, right and bottom) with corners of radius `radius`:
/// four sides and four quarter curves.
fn rounded(
    (left, top, right, bottom): (Length, Length, Length, Length),
    radius: Length,
) -> [PathCommand; 9] {
    let k = stroke::kappa(radius);
    [
        PathCommand::MoveTo(Point {
            x: left,
            y: top + radius,
        }),
        PathCommand::CubicTo(
            Point {
                x: left,
                y: top + radius - k,
            },
            Point {
                x: left + radius - k,
                y: top,
            },
            Point {
                x: left + radius,
                y: top,
            },
        ),
        PathCommand::LineTo(Point {
            x: right - radius,
            y: top,
        }),
        PathCommand::CubicTo(
            Point {
                x: right - radius + k,
                y: top,
            },
            Point {
                x: right,
                y: top + radius - k,
            },
            Point {
                x: right,
                y: top + radius,
            },
        ),
        PathCommand::LineTo(Point {
            x: right,
            y: bottom - radius,
        }),
        PathCommand::CubicTo(
            Point {
                x: right,
                y: bottom - radius + k,
            },
            Point {
                x: right - radius + k,
                y: bottom,
            },
            Point {
                x: right - radius,
                y: bottom,
            },
        ),
        PathCommand::LineTo(Point {
            x: left + radius,
            y: bottom,
        }),
        PathCommand::CubicTo(
            Point {
                x: left + radius - k,
                y: bottom,
            },
            Point {
                x: left,
                y: bottom - radius + k,
            },
            Point {
                x: left,
                y: bottom - radius,
            },
        ),
        PathCommand::Close,
    ]
}

#[cfg(test)]
mod tests;
