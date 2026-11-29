use f_office_paint::Turn;

use super::turned;

const UP: Turn = Turn {
    xx: 0,
    yx: -Turn::SCALE,
    xy: Turn::SCALE,
    yy: 0,
};

#[test]
fn keeps_a_level_line_in_place() {
    assert_eq!(turned(None, (100, 200), (130, 210)), (130, 210));
}

#[test]
fn turns_a_line_up_the_page_about_its_reference_point() {
    // Along the line goes up the page, and down the glyph goes right.
    assert_eq!(turned(Some(UP), (100, 200), (130, 210)), (110, 170));
}

#[test]
fn turns_a_line_upside_down_about_its_reference_point() {
    let half = Turn {
        xx: -Turn::SCALE,
        yx: 0,
        xy: 0,
        yy: -Turn::SCALE,
    };
    assert_eq!(turned(Some(half), (100, 200), (130, 210)), (70, 190));
}
