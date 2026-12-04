//! The lines before a frame at the text whose distance above it reaches over them.

use f_office_units::Length;

use crate::layout::testing::{find, on_base, p, pass_with};
use crate::numbering::Numbering;

/// The tops of the lines of a paragraph "a" with `lead_after` twips after it, of a frame at the
/// text after it whose paragraph has `after` twips after it and whose distance above and below
/// it is `v_space` twips, and of a paragraph "b" after the frame, in the compatibility mode
/// `mode`.
fn lines(lead_after: u32, after: u32, v_space: u32, mode: u32) -> Vec<Length> {
    let body = format!(
        r#"<w:p><w:pPr><w:spacing w:after="{lead_after}"/></w:pPr><w:r><w:t>a</w:t></w:r></w:p><w:p><w:pPr><w:framePr w:w="4320" w:vSpace="{v_space}" w:wrap="notBeside" w:vAnchor="text" w:hAnchor="page" w:xAlign="center" w:y="1"/><w:spacing w:after="{after}"/></w:pPr><w:r><w:t>q</w:t></w:r></w:p>{}"#,
        p("b")
    );
    let pass = pass_with(
        &body,
        ("", Some(mode)),
        None,
        Numbering::default(),
        on_base(),
    );
    pass.lines.iter().map(|line| line.top).collect()
}

/// The tops of the first line of a paragraph and of the first line of the frame after it, with
/// a paragraph after the frame, when the frame's distance above and below it is `v_space`
/// twips.
fn tops(v_space: u32) -> Option<(Length, Length)> {
    let body = format!(
        r#"{}<w:p><w:pPr><w:framePr w:w="4320" w:vSpace="{v_space}" w:wrap="notBeside" w:vAnchor="text" w:hAnchor="page" w:xAlign="center" w:y="1"/></w:pPr><w:r><w:t>q</w:t></w:r></w:p>{}"#,
        p("a"),
        p("b")
    );
    let pass = pass_with(&body, ("", None), None, Numbering::default(), on_base());
    Some((pass.lines.first()?.top, pass.lines.get(1)?.top))
}

#[test]
fn moves_the_line_before_a_frame_below_it_when_the_frame_s_distance_reaches_over_it() {
    let (before, frame) = tops(187).expect("two lines");
    assert!(before > frame, "{before:?} {frame:?}");
}

#[test]
fn keeps_the_line_before_a_frame_without_a_distance_above_it() {
    let (before, frame) = tops(0).expect("two lines");
    assert!(before < frame, "{before:?} {frame:?}");
}

#[test]
fn ends_a_frame_below_its_paragraph_s_space_after() {
    let without = lines(240, 0, 0, 15);
    let with = lines(240, 320, 0, 15);
    let after = Length::from_twips(320).expect("a length");
    assert_eq!(with.get(2).copied(), without.get(2).map(|&top| top + after));
}

#[test]
fn moves_the_last_line_before_a_frame_with_its_space_after_before_mode_15() {
    let older = lines(240, 0, 187, 14);
    let newer = lines(240, 0, 187, 15);
    assert!(older[0] > older[1], "{older:?}");
    assert!(newer[0] < newer[1], "{newer:?}");
}

fn around_pass(lead: &str, width: u32, wrap: &str, y: i32, v_space: u32) -> crate::layout::Pass {
    let body = format!(
        r#"{}{lead}<w:p><w:pPr><w:framePr w:w="{width}" w:vSpace="{v_space}" w:wrap="{wrap}" w:vAnchor="text" w:hAnchor="margin" w:x="0" w:y="{y}"/></w:pPr><w:r><w:t>f</w:t></w:r></w:p>{}"#,
        p("t"),
        p("z")
    );
    pass_with(&body, ("", Some(15)), None, Numbering::default(), on_base())
}

#[test]
fn wraps_preceding_lines_for_around_and_negative_y_frames() {
    // Full-width wrap="auto" with negative y + vSpace pushes both visible and empty preceding
    // paragraphs below the frame, while wrap="none" leaves the preceding paragraph above it.
    let wide = around_pass(&p("a"), 9360, "auto", -180, 240).list;
    assert!(find(&wide, 'f').2 < find(&wide, 'a').2 && find(&wide, 'a').2 < find(&wide, 'z').2);
    let empty_moved = around_pass(&p(""), 9360, "auto", -180, 240).list;
    let empty_none = around_pass(&p(""), 9360, "none", -180, 240).list;
    assert!(find(&empty_moved, 'z').2 > find(&empty_none, 'z').2);

    // Negative y reaches upward even with vSpace=0 (for both around and notBeside).
    for wrap in ["around", "notBeside"] {
        let neg = around_pass(&p("a"), 9360, wrap, -200, 0).list;
        assert!(find(&neg, 'f').2 < find(&neg, 'a').2, "wrap={wrap}");
    }

    // Narrow wrap="around" wraps the overlapping preceding line beside the frame.
    let narrow = around_pass(&p("a"), 3000, "around", -200, 240).list;
    let (t, a, f) = (find(&narrow, 't'), find(&narrow, 'a'), find(&narrow, 'f'));
    assert!(t.2 < a.2 && a.2 == f.2 && a.1 > t.1, "{t:?} {a:?} {f:?}");
}
