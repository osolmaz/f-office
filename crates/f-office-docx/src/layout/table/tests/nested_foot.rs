//! The line that closes a table in a cell of a row that splits at the foot of a page, and the
//! outer table's line below the cell's part (`NestedPartFoot`).

use f_office_paint::Item;
use f_office_units::Length;

use crate::grid::DOT;
use crate::layout::testing::{NORMAL, on_base_with, p, pass_with, table};
use crate::numbering::Numbering;
use crate::quirks::NestedPartFoot;

/// Table borders single and black: the top line `top` and the bottom line `bottom` eighths of a
/// point wide, every other line 4; a width of 0 is `nil`.
pub(super) fn borders(top: u32, bottom: u32) -> String {
    let line = |size: u32| {
        if size == 0 {
            r#"w:val="nil""#.to_owned()
        } else {
            format!(r#"w:val="single" w:sz="{size}" w:space="0" w:color="000000""#)
        }
    };
    let (thin, top, bottom) = (line(4), line(top), line(bottom));
    format!(
        "<w:tblBorders><w:top {top}/><w:left {thin}/><w:bottom {bottom}/><w:right {thin}/><w:insideH {thin}/><w:insideV {thin}/></w:tblBorders>"
    )
}

/// The top and the height in grid dots of the lowest line across page 1 of the inner table, and
/// the top of the lowest line of the outer table there, with `variant`. The inner table of 80
/// rows that cannot split, whose bottom line is 1.5 pt wide, stands in the first of the two
/// cells of an outer row that splits over the page.
fn foot_lines(variant: NestedPartFoot) -> ((i64, i64), i64) {
    let line = p("x");
    let cells = [line.as_str()];
    let rows: Vec<(&str, &[&str])> = vec![("<w:cantSplit/>", &cells[..]); 80];
    let inner = table(&borders(4, 12), &[1800], &rows) + "<w:p/>";
    let body = table(&borders(4, 4), &[2000, 1000], &[("", &[&inner, &p("c")])]);
    let target = on_base_with(|profile| profile.with_variant(variant));
    let list = pass_with(&body, (NORMAL, None), None, Numbering::default(), target).list;
    let across: Vec<_> = list.pages()[0]
        .items()
        .iter()
        .filter_map(|item| match item {
            Item::Rect(r) if r.height.units() < 20 * DOT && r.width.units() > 200 * DOT => Some((
                r.x.units(),
                r.x.units() + r.width.units(),
                r.y.units() / DOT,
                r.height.units() / DOT,
            )),
            _ => None,
        })
        .collect();
    // The inner table's lines end before the outer table's first cell does, 1,950 twips right
    // of the table's left edge; the outer lines of its second cell end at its right edge.
    let left = across.iter().map(|line| line.0).min().unwrap_or(0);
    let right = across.iter().map(|line| line.1).max().unwrap_or(0);
    let inner_end = left + 1_950 * Length::UNITS_PER_TWIP;
    let lowest = |keep: &dyn Fn(i64) -> bool| {
        across
            .iter()
            .filter(|line| keep(line.1))
            .max_by_key(|line| line.2)
            .map_or((0, 0), |line| (line.2, line.3))
    };
    (
        lowest(&|end| end < inner_end),
        lowest(&|end| end >= right - 20 * DOT).0,
    )
}

#[test]
fn lays_the_outer_foot_line_on_the_inner_rows_bottom_lines_where_the_target_does() {
    let ((inner_top, inner_height), outer_top) = foot_lines(NestedPartFoot::OnLine);
    // The inner table's last row on the page draws its inside line across, of 0.5 pt.
    assert!(
        inner_height * DOT < Length::UNITS_PER_POINT,
        "{inner_height}"
    );
    assert_eq!(outer_top, inner_top);
}

#[test]
fn ends_the_outer_part_below_the_inner_tables_bottom_line_on_a_target_that_does() {
    let ((inner_top, inner_height), outer_top) = foot_lines(NestedPartFoot::BelowLine);
    // The inner part ends with the table's bottom line of 1.5 pt, as at a page's foot, and the
    // outer line starts below it, within a dot of its foot.
    assert!(
        inner_height * DOT > Length::UNITS_PER_POINT,
        "{inner_height}"
    );
    assert!(
        (outer_top - (inner_top + inner_height)).abs() <= 1,
        "{inner_top} {inner_height} {outer_top}"
    );
}
