//! The place down the page of a frame placed from the page or the margin (quirk `FrameTop`).

use f_office_units::Length;

use crate::layout::testing::{on_base_with, p, pass_with};
use crate::numbering::Numbering;
use crate::quirks::FrameTop;

/// The top of the first line of a frame with the frame properties `frame` down the page, in
/// compatibility mode 15, on a device whose frames take `rule`. In a lower mode, a frame from the
/// margin without an offset or an alignment down follows the text.
fn frame_line_top(frame: &str, rule: FrameTop) -> Option<Length> {
    let body = format!(
        r#"<w:p><w:pPr><w:framePr w:w="3000" w:wrap="notBeside" w:hAnchor="page" w:x="1440" {frame}/></w:pPr><w:r><w:t>a</w:t></w:r></w:p>{}"#,
        p("z")
    );
    let target = on_base_with(|p| p.with_variant(rule));
    let pass = pass_with(&body, ("", Some(15)), None, Numbering::default(), target);
    pass.lines.first().map(|line| line.top)
}

#[test]
fn raises_a_frame_placed_from_the_page_or_the_margin_by_one_twip() {
    let twip = Length::from_units(Length::UNITS_PER_TWIP);
    for frame in [
        r#"w:vAnchor="page" w:y="2003""#,
        r#"w:vAnchor="margin" w:y="2003""#,
        r#"w:vAnchor="margin""#,
    ] {
        let at = frame_line_top(frame, FrameTop::AtOffset);
        let higher = frame_line_top(frame, FrameTop::TwipHigher);
        assert_eq!(
            at.zip(higher).map(|(at, higher)| at - higher),
            Some(twip),
            "{frame}"
        );
    }
}

#[test]
fn keeps_a_frame_placed_from_the_text_or_aligned_down_at_its_place() {
    for frame in [
        r#"w:vAnchor="text" w:y="2003""#,
        r#"w:vAnchor="margin" w:yAlign="center""#,
        r#"w:vAnchor="page" w:yAlign="bottom" w:y="2003""#,
    ] {
        let at = frame_line_top(frame, FrameTop::AtOffset);
        assert!(at.is_some(), "{frame}");
        assert_eq!(at, frame_line_top(frame, FrameTop::TwipHigher), "{frame}");
    }
}
