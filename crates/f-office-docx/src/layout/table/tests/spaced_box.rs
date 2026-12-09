//! The pieces in which a table with cell spacing paints the own box of each cell
//! (`SpacedBoxPieces`).

use f_office_paint::{DisplayList, Item, Rgb};
use f_office_units::Length;

use crate::grid::DOT;
use crate::layout::testing::{NORMAL, on_base_with, p, pass_with, table};
use crate::numbering::Numbering;
use crate::quirks::SpacedBoxPieces::{self, CornerSquares, WholeLines};

/// The color of the cell's top line.
const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };

/// The color of the cell's left line.
const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };

/// A rectangle of the page in length units, x, y, width and height, with its color.
type Colored = ((i64, i64, i64, i64), Rgb);

/// Lays out a table of one row of one cell with a cell spacing of 40 twips, whose own box has a
/// red top line of `top` eighths and a blue left line of `left` eighths, under `pieces`, and
/// gives the rectangles of those two lines in their order of painting.
fn cell_box(top: u32, left: u32, pieces: SpacedBoxPieces) -> Vec<Colored> {
    let lines = format!(
        r#"<w:top w:val="single" w:sz="{top}" w:color="FF0000"/><w:left w:val="single" w:sz="{left}" w:color="0000FF"/>"#
    );
    spaced_box(&lines, pieces)
}

/// [`cell_box`] with a box of all four lines: the top and the bottom line red and of
/// `across` eighths, the left and the right line blue and of `down` eighths.
fn closed_box(across: u32, down: u32, pieces: SpacedBoxPieces) -> Vec<Colored> {
    let lines = format!(
        r#"<w:top w:val="single" w:sz="{across}" w:color="FF0000"/><w:left w:val="single" w:sz="{down}" w:color="0000FF"/><w:bottom w:val="single" w:sz="{across}" w:color="FF0000"/><w:right w:val="single" w:sz="{down}" w:color="0000FF"/>"#
    );
    spaced_box(&lines, pieces)
}

/// The rectangles of the red and the blue lines of a spaced cell's box whose `w:tcBorders`
/// holds `lines`, laid out under `pieces`, in their order of painting.
fn spaced_box(lines: &str, pieces: SpacedBoxPieces) -> Vec<Colored> {
    let props = r#"<w:tblCellSpacing w:w="40" w:type="dxa"/>"#;
    let cell = format!(
        r"<w:tcPr><w:tcBorders>{lines}</w:tcBorders></w:tcPr>{}",
        p("a")
    );
    let body = table(props, &[3000], &[("", &[cell.as_str()])]) + &p("z");
    let target = on_base_with(|profile| profile.with_variant(pieces));
    let list: DisplayList =
        pass_with(&body, (NORMAL, None), None, Numbering::default(), target).list;
    list.pages()[0]
        .items()
        .iter()
        .filter_map(|item| match item {
            Item::Rect(r) if r.color == RED || r.color == BLUE => Some((
                [r.x, r.y, r.width, r.height].map(Length::units).into(),
                r.color,
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn paints_each_corner_of_a_spaced_cell_s_box_in_the_top_line_s_color() {
    // Lines of one thickness: the corner is painted in the left line's color and then in the
    // top line's, the top line runs from the corner on, and the left line starts below it.
    let pieces = cell_box(4, 4, CornerSquares);
    let [(corner, BLUE), (again, RED), (across, RED), (down, BLUE)] = pieces[..] else {
        panic!("four pieces in order: {pieces:?}");
    };
    assert_eq!(corner, again);
    assert_eq!(across.0, corner.0 + corner.2);
    assert_eq!(down.1, corner.1 + corner.3);
    // Lines of two thicknesses: the top line runs over the corner, and the left line starts
    // below it; no piece takes the left line's color at the corner.
    let pieces = cell_box(12, 4, CornerSquares);
    let [(across, RED), (down, BLUE)] = pieces[..] else {
        panic!("two pieces in order: {pieces:?}");
    };
    assert_eq!(across.0, down.0);
    assert_eq!(down.1, across.1 + across.3);
}

#[test]
fn paints_a_spaced_cell_s_side_lines_whole_over_the_corners_otherwise() {
    for (top, left) in [(4, 4), (12, 4)] {
        let pieces = cell_box(top, left, WholeLines);
        let [(across, RED), (down, BLUE)] = pieces[..] else {
            panic!("two whole lines in order: {pieces:?}");
        };
        assert_eq!((down.0, down.1), (across.0, across.1));
    }
}

/// The smallest box around the rectangles of `pieces` whose color is one of `colors`, as left,
/// top, right and bottom.
fn extent(pieces: &[Colored], colors: &[Rgb]) -> (i64, i64, i64, i64) {
    let mut out = (i64::MAX, i64::MAX, i64::MIN, i64::MIN);
    for &((x, y, width, height), _) in pieces.iter().filter(|(_, c)| colors.contains(c)) {
        out = (
            out.0.min(x),
            out.1.min(y),
            out.2.max(x + width),
            out.3.max(y + height),
        );
    }
    out
}

#[test]
fn puts_the_pieces_of_a_spaced_cell_s_box_on_whole_dots() {
    // The right and the bottom line lie a line's width inside the box's edge, between two dots:
    // each piece starts on a whole dot, as the whole lines do, and with lines of one width the
    // pieces cover what the whole lines cover.
    for (across, down) in [(4, 4), (12, 4), (4, 12), (12, 12)] {
        let pieces = closed_box(across, down, CornerSquares);
        for ((x, y, _, _), _) in &pieces {
            assert_eq!((x % DOT, y % DOT), (0, 0), "{across}, {down}");
        }
        if across == down {
            let whole = closed_box(across, down, WholeLines);
            assert_eq!(
                extent(&pieces, &[RED, BLUE]),
                extent(&whole, &[RED, BLUE]),
                "{across}"
            );
        }
    }
}
