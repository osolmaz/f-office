//! Tests of the dashes of border lines.

use f_office_units::Length;

use super::Direction;
use crate::props::DashStyle;

/// The dashes of a piece from 0 to `end` units along, `width` units across, as start and end
/// along it.
fn dash_spans(dash: DashStyle, end: i64, width: i64, direction: Direction) -> Vec<(i64, i64)> {
    spans_between(dash, (0, end), width, direction)
}

/// The dashes of a piece from `start` to `end` units along the page, `width` units across, as
/// start and end along it.
fn spans_between(
    dash: DashStyle,
    (start, end): (i64, i64),
    width: i64,
    direction: Direction,
) -> Vec<(i64, i64)> {
    let u = Length::from_units;
    let piece = if direction == Direction::Across {
        f_office_units::Edges {
            left: u(start),
            top: u(50),
            right: u(end),
            bottom: u(50 + width),
        }
    } else {
        f_office_units::Edges {
            left: u(50),
            top: u(start),
            right: u(50 + width),
            bottom: u(end),
        }
    };
    super::dashes(piece, dash, direction)
        .into_iter()
        .map(|b| {
            if direction == Direction::Across {
                (b.left.units(), b.right.units())
            } else {
                (b.top.units(), b.bottom.units())
            }
        })
        .collect()
}

#[test]
fn dashes_a_piece_from_its_start_and_cuts_the_last_dash_at_its_end() {
    assert_eq!(
        dash_spans(DashStyle::Dotted, 10, 2, Direction::Across),
        [(0, 2), (4, 6), (8, 10)]
    );
    assert_eq!(
        dash_spans(DashStyle::Dotted, 9, 2, Direction::Across),
        [(0, 2), (4, 6), (8, 9)]
    );
    assert_eq!(
        dash_spans(DashStyle::Dashed, 9, 1, Direction::Down),
        [(0, 3), (4, 7), (8, 9)]
    );
    assert_eq!(
        dash_spans(DashStyle::DotDash, 14, 1, Direction::Across),
        [(0, 3), (4, 5), (6, 9), (10, 11), (12, 14)]
    );
    assert_eq!(
        dash_spans(DashStyle::DotDotDash, 13, 1, Direction::Down),
        [(0, 3), (4, 5), (6, 7), (8, 11), (12, 13)]
    );
    // A junction square, as long as the line is wide, is one whole dash.
    assert_eq!(
        dash_spans(DashStyle::Dotted, 2, 2, Direction::Across),
        [(0, 2)]
    );
}

#[test]
fn fixes_the_dashes_of_a_small_gap_line_to_the_page() {
    // Dashes of four widths and gaps of one, from the page's edge: a piece from 7 to 31 units
    // of a line 2 units wide starts in the dash from 0 to 8, and its last dash is cut at 31.
    assert_eq!(
        spans_between(DashStyle::SmallGap, (7, 31), 2, Direction::Across),
        [(7, 8), (10, 18), (20, 28), (30, 31)]
    );
    // A piece that starts in a gap starts with the next dash, and so does one that runs down.
    assert_eq!(
        spans_between(DashStyle::SmallGap, (9, 21), 2, Direction::Down),
        [(10, 18), (20, 21)]
    );
    // From the page's edge, the pattern is the style's own.
    assert_eq!(
        dash_spans(DashStyle::SmallGap, 12, 1, Direction::Across),
        [(0, 4), (5, 9), (10, 12)]
    );
}

#[test]
fn counts_a_repeat_more_for_dashes_fixed_to_the_page() {
    let u = Length::from_units;
    let piece = f_office_units::Edges {
        left: u(9),
        top: u(0),
        right: u(31),
        bottom: u(2),
    };
    let drawn = super::dashes(piece, DashStyle::SmallGap, Direction::Across).len();
    assert!(super::dash_count(piece, DashStyle::SmallGap, Direction::Across) >= drawn);
}

#[test]
fn keeps_squares_at_the_ends_of_small_gap_lines_alone() {
    assert!(super::squares_at_ends(Some(DashStyle::SmallGap)));
    assert!(!super::squares_at_ends(Some(DashStyle::Dashed)));
    assert!(!super::squares_at_ends(None));
}
