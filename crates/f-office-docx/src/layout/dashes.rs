//! The dashes of border lines: how a line of a dash style of `ST_Border` is drawn as its dashes
//! along its length, for the lines of tables and of paragraph borders.

use f_office_units::{Edges, Length};

use crate::params::MAX_DASHED_PAGE_ITEMS;
use crate::props::DashStyle;

/// The way that a border line runs: across the page, as a horizontal line does, or down it,
/// as a vertical line does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::layout) enum Direction {
    Across,
    Down,
}

impl Direction {
    /// The way that the line with the edges `b` runs: across when it is wider than high.
    pub(in crate::layout) fn of(b: Edges<Length>) -> Self {
        if b.width() > b.height() {
            Self::Across
        } else {
            Self::Down
        }
    }
}

/// The start and the end of the box `b` in `direction`: its left and right edges across, its
/// top and bottom down.
pub(in crate::layout) fn span(b: Edges<Length>, direction: Direction) -> (Length, Length) {
    match direction {
        Direction::Across => (b.left, b.right),
        Direction::Down => (b.top, b.bottom),
    }
}

/// The part of the line `b` that runs in `direction` from `a` to `z` along its length.
pub(in crate::layout) fn along(
    b: Edges<Length>,
    (a, z): (Length, Length),
    direction: Direction,
) -> Edges<Length> {
    match direction {
        Direction::Across => Edges {
            left: a,
            right: z,
            ..b
        },
        Direction::Down => Edges {
            top: a,
            bottom: z,
            ..b
        },
    }
}

/// The rectangles that draw the piece `b` of a line of the dash style `dash` that runs in
/// `direction`, on a page whose body holds `held` items before them: the piece's dashes, or the
/// piece whole when it has no dash style or when its dashes would take the page beyond
/// [`MAX_DASHED_PAGE_ITEMS`] items. Says whether the limit made the piece whole.
pub(in crate::layout) fn drawn_piece(
    b: Edges<Length>,
    dash: Option<DashStyle>,
    direction: Direction,
    held: usize,
) -> (Vec<Edges<Length>>, bool) {
    match dash {
        Some(dash)
            if held.saturating_add(dash_count(b, dash, direction)) <= MAX_DASHED_PAGE_ITEMS =>
        {
            (dashes(b, dash, direction), false)
        }
        Some(_) => (vec![b], true),
        None => (vec![b], false),
    }
}

/// The start and the end of the piece `b` along its line, which runs in `direction`, and the
/// line's width across it.
fn along_and_across(b: Edges<Length>, direction: Direction) -> (Length, Length, Length) {
    let (start, end) = span(b, direction);
    let width = match direction {
        Direction::Across => b.height(),
        Direction::Down => b.width(),
    };
    (start, end, width)
}

/// At least as many dashes as [`dashes`] gives the piece `b` of a line of the dash style
/// `dash`: the dashes of each repeat of the style's pattern that the piece reaches into.
fn dash_count(b: Edges<Length>, dash: DashStyle, direction: Direction) -> usize {
    let (start, end, width) = along_and_across(b, direction);
    let pattern = dash.pattern();
    let widths: i64 = pattern.iter().sum();
    let repeat = width.units().saturating_mul(widths);
    if repeat <= 0 {
        return 1;
    }
    let repeats = (end - start).units().max(0) / repeat + 1;
    usize::try_from(repeats)
        .unwrap_or(usize::MAX)
        .saturating_mul(pattern.len().div_ceil(2))
}

/// The dashes of the piece `b` of a line of the dash style `dash`: from a dash at the piece's
/// left end, or its top end for a piece that runs down, each dash and each gap the number of
/// the line's widths across that the style's pattern gives, and the last dash cut at the
/// piece's end. A piece without a width is drawn whole.
fn dashes(b: Edges<Length>, dash: DashStyle, direction: Direction) -> Vec<Edges<Length>> {
    let (start, end, width) = along_and_across(b, direction);
    if width <= Length::ZERO {
        return vec![b];
    }
    let mut out = Vec::new();
    let mut at = start;
    // The pattern alternates a dash and a gap, from a dash.
    for (index, widths) in dash.pattern().iter().cycle().enumerate() {
        if at >= end {
            break;
        }
        let next = at + width * *widths;
        if index % 2 == 0 {
            out.push(along(b, (at, next.min(end)), direction));
        }
        at = next;
    }
    out
}

#[cfg(test)]
mod tests;
