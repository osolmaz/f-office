//! The line above a table in a cell of a row that splits, where its rows go on at the top of
//! the next page (`NestedPartTop`).

use f_office_paint::Item;
use f_office_units::Length;

use super::nested_foot::borders;
use crate::grid::DOT;
use crate::layout::testing::{NORMAL, on_base_with, p, pass_with, table};
use crate::numbering::Numbering;
use crate::quirks::NestedPartTop;

/// The lines across the inner table at the top of page 2, as (top, height) in grid dots from
/// the top, with `variant`. The inner table of 80 rows of `lines` lines each, whose top line is
/// `top` eighths of a point wide (0 for `nil`) and whose other lines are 0.5 pt, stands in the
/// first of the two cells of an outer row that splits over the page; its rows cannot split when
/// they have one line.
fn top_lines(variant: NestedPartTop, top: u32, lines: usize) -> Vec<(i64, i64)> {
    let line = p("x");
    let cell = vec![line.as_str(); lines].concat();
    let cells = [cell.as_str()];
    let properties = if lines == 1 { "<w:cantSplit/>" } else { "" };
    let rows: Vec<(&str, &[&str])> = vec![(properties, &cells[..]); 80];
    let inner = table(&borders(top, 4), &[1800], &rows) + "<w:p/>";
    let body = table(&borders(4, 4), &[2000, 1000], &[("", &[&inner, &p("c")])]);
    let target = on_base_with(|profile| profile.with_variant(variant));
    let list = pass_with(&body, (NORMAL, None), None, Numbering::default(), target).list;
    let across: Vec<_> = list.pages()[1]
        .items()
        .iter()
        .filter_map(|item| match item {
            Item::Rect(r) if r.height.units() < 20 * DOT && r.width.units() > 200 * DOT => Some((
                r.x.units(),
                r.x.units() + r.width.units(),
                r.y.units(),
                r.height.units(),
            )),
            _ => None,
        })
        .collect();
    // The inner table's lines end before the outer table's first cell does, 1,950 twips right
    // of the table's left edge; the outer table's top line runs on to its right edge.
    let left = across.iter().map(|line| line.0).min().unwrap_or(0);
    let inner_end = left + 1_950 * Length::UNITS_PER_TWIP;
    let first = across.iter().map(|line| line.2).min().unwrap_or(0);
    let mut inner: Vec<_> = across
        .iter()
        .filter(|line| line.1 < inner_end && line.2 < first + 40 * DOT)
        .map(|line| ((line.2 - first) / DOT, line.3 / DOT))
        .collect();
    inner.sort_unstable();
    inner.dedup();
    inner
}

#[test]
fn starts_the_inner_part_with_the_line_between_rows_where_the_target_does() {
    // The line of 0.5 pt between rows (2 dots of the base grid), below the outer table's top
    // line.
    assert_eq!(top_lines(NestedPartTop::RowBefore, 12, 1), [(2, 2)]);
}

#[test]
fn starts_the_inner_part_with_the_tables_top_line_on_a_target_that_does() {
    // The inner table's top line of 1.5 pt, below the outer table's top line.
    assert_eq!(top_lines(NestedPartTop::TableTop, 12, 1), [(2, 6)]);
    // Its top line `nil`: no line.
    assert_eq!(top_lines(NestedPartTop::TableTop, 0, 1), []);
}

#[test]
fn starts_a_later_part_of_an_inner_row_with_the_tables_top_line_on_a_target_that_does() {
    // Rows of 50 lines split over the page; on page 2 the part of a row takes the table's top
    // line, here `nil`: no line.
    assert_eq!(top_lines(NestedPartTop::RowBefore, 0, 50), [(2, 2)]);
    assert_eq!(top_lines(NestedPartTop::TableTop, 0, 50), []);
}
