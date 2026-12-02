//! The second fills of a filled cell over each of its text lines (`CellLineFills`).

use f_office_paint::Item;

use crate::grid::DOT;
use crate::layout::testing::{NORMAL, marked, on_base_with, p, pass_with, table};
use crate::numbering::Numbering;
use crate::quirks::CellLineFills;

/// The fills of the first page of `body` with the cells' line fills `fills`, as their left
/// and right x in layout units and their top and bottom in dots, in painting order.
fn blue_fills(body: &str, fills: CellLineFills) -> Vec<(i64, i64, i64, i64)> {
    let target = on_base_with(|profile| profile.with_variant(fills));
    let list = pass_with(body, (NORMAL, None), None, Numbering::default(), target).list;
    list.pages()[0]
        .items()
        .iter()
        .filter_map(|item| match item {
            Item::Rect(r) if r.color.b == 0x79 => Some((
                r.x.units(),
                r.x.units() + r.width.units(),
                r.y.units() / DOT,
                (r.y.units() + r.height.units()) / DOT,
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn fills_a_filled_cell_again_over_each_of_its_lines_on_a_target_that_does() {
    // A filled cell of two paragraphs, the first of several lines, beside a cell without a
    // fill. With `EachLine`, the cell's own fill comes first, then one fill over each of its
    // lines, narrower than the cell's fill by its margins, each line's right below the one
    // above it; with `CellOnly`, the cell's fill alone.
    let shading = r#"<w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="1F4E79"/></w:tcPr>"#;
    let long = "a ".repeat(40);
    let filled = format!("{shading}{}{}", p(&long), p("b"));
    let body = table("", &[2000, 2000], &[("", &[&filled, &p("c")])]);
    let once = blue_fills(&body, CellLineFills::CellOnly);
    assert_eq!(once.len(), 1, "{once:?}");
    let each = blue_fills(&body, CellLineFills::EachLine);
    assert!(each.len() > 3, "{each:?}");
    let (cell, lines) = (each[0], &each[1..]);
    assert_eq!(cell, once[0]);
    assert!(
        lines.iter().all(|line| line.0 > cell.0 && line.1 < cell.1),
        "{each:?}"
    );
    assert!(
        lines.windows(2).all(|pair| pair[1].2 == pair[0].3),
        "{each:?}"
    );
    assert!(lines.iter().all(|line| line.3 > line.2), "{each:?}");
}

#[test]
fn ends_the_last_line_fill_of_a_cell_where_the_cell_ends_its_automatic_space_after() {
    // A filled cell of one paragraph with automatic space before and after, which a table
    // style can give: the cell's top and end remove both, so the fill of its one line is that
    // of the same paragraph without spacing.
    let shading = r#"<w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="1F4E79"/></w:tcPr>"#;
    let auto = r#"<w:spacing w:before="100" w:beforeAutospacing="1" w:after="100" w:afterAutospacing="1"/>"#;
    let fills = |paragraph: &str| {
        let body = table("", &[2000], &[("", &[&format!("{shading}{paragraph}")])]);
        blue_fills(&body, CellLineFills::EachLine)
    };
    let plain = fills(&p("b"));
    let spaced = fills(&marked(auto, "b"));
    assert_eq!(plain.len(), 2, "{plain:?}");
    assert_eq!(spaced, plain);
}

#[test]
fn fills_only_the_lines_of_a_merged_region_that_stay_on_the_page() {
    // A filled cell merges down over 60 rows and holds 150 lines, more than the page holds.
    // The lines that go on to the next page wait for it, laid out from its top: they get no
    // fill on this page, so that the fills of the lines on it run down the page in order.
    let shading = r#"<w:shd w:val="clear" w:color="auto" w:fill="1F4E79"/>"#;
    let first = format!(
        r#"<w:tcPr><w:vMerge w:val="restart"/>{shading}</w:tcPr>{}"#,
        p("b").repeat(150)
    );
    let later = r"<w:tcPr><w:vMerge/></w:tcPr><w:p/>".to_owned();
    let side = p("c");
    let mut cells = vec![[first.as_str(), side.as_str()]];
    cells.extend((1..60).map(|_| [later.as_str(), side.as_str()]));
    let rows: Vec<(&str, &[&str])> = cells.iter().map(|row| ("", &row[..])).collect();
    let body = table("", &[2000, 2000], &rows);
    let each = blue_fills(&body, CellLineFills::EachLine);
    let lines = each.get(1..).unwrap_or_default();
    assert!(lines.len() > 20, "{each:?}");
    assert!(
        lines.windows(2).all(|pair| pair[1].2 >= pair[0].3),
        "{each:?}"
    );
}
