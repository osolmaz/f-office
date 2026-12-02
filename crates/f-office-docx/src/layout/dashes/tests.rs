//! Tests of the dashes of border lines.

use f_office_units::Length;

use super::Direction;
use crate::props::DashStyle;

/// The dashes of a piece from 0 to `end` units along, `width` units across, as start and end
/// along it.
fn dash_spans(dash: DashStyle, end: i64, width: i64, direction: Direction) -> Vec<(i64, i64)> {
    let u = Length::from_units;
    let piece = if direction == Direction::Across {
        f_office_units::Edges {
            left: u(0),
            top: u(50),
            right: u(end),
            bottom: u(50 + width),
        }
    } else {
        f_office_units::Edges {
            left: u(50),
            top: u(0),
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
