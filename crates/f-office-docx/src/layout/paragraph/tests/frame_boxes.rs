//! How far down the box of a frame's last paragraph reaches in a frame with a height that its
//! paragraphs do not fill (quirk `FrameLastBox`).

use crate::layout::testing::{du, on_base_with, p, pass_with, rects};
use crate::numbering::Numbering;
use crate::quirks::FrameLastBox;

/// A rectangle of a page in device dots: x, y, width and height, as `rects` gives it.
type Rect = (i64, i64, i64, i64);

/// A box of single lines of 1 pt, 1 pt from the text, on every side.
const BOX: &str = r#"<w:pBdr><w:top w:val="single" w:sz="8" w:space="1"/><w:left w:val="single" w:sz="8" w:space="1"/><w:bottom w:val="single" w:sz="8" w:space="1"/><w:right w:val="single" w:sz="8" w:space="1"/></w:pBdr>"#;

/// A gray fill.
const FILL: &str = r#"<w:shd w:val="clear" w:color="auto" w:fill="D9D9D9"/>"#;

/// The frame's top, 1,440 twips from the page's top, and its height, 4,000 twips.
const FRAME: (i64, i64) = (1_440, 4_000);

/// The rectangles of the first page, sorted, of a frame of the height `rule` (`exact` or
/// `atLeast`) whose two paragraphs have the properties `first` and `last`, laid out under
/// `reach`.
fn drawn(rule: &str, (first, last): (&str, &str), reach: FrameLastBox) -> Vec<Rect> {
    let (y, h) = FRAME;
    let paragraph = |props: &str, text: &str| {
        format!(
            r#"<w:p><w:pPr><w:framePr w:w="3000" w:h="{h}" w:hRule="{rule}" w:wrap="notBeside" w:vAnchor="page" w:hAnchor="page" w:x="1440" w:y="{y}"/>{props}<w:spacing w:before="0" w:after="0"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
        )
    };
    let body = paragraph(first, "a") + &paragraph(last, "b") + &p("z");
    let target = on_base_with(|profile| profile.with_variant(reach));
    let output = pass_with(&body, ("", Some(15)), None, Numbering::default(), target);
    let mut drawn = rects(&output.list, 0);
    drawn.sort_unstable();
    drawn
}

/// The lowest dot that the rectangles reach.
fn lowest(drawn: &[Rect]) -> i64 {
    drawn.iter().map(|r| r.1 + r.3).max().unwrap_or(0)
}

/// The frame's bottom in dots, its top plus its height, rounded to the nearest dot.
fn frame_bottom() -> i64 {
    let (y, h) = FRAME;
    du(y + h)
}

#[test]
fn draws_the_last_box_down_to_the_bottom_of_a_frame_with_a_height() {
    for rule in ["exact", "atLeast"] {
        let line = drawn(rule, (BOX, BOX), FrameLastBox::ToLastLine);
        let frame = drawn(rule, (BOX, BOX), FrameLastBox::ToFrameBottom);
        // The same rectangles, the last box's bottom line and side lines lower.
        assert_eq!(line.len(), frame.len(), "{rule}: {line:?} {frame:?}");
        assert!(lowest(&line) < frame_bottom() - 100, "{rule}: {line:?}");
        assert!(
            (lowest(&frame) - frame_bottom()).abs() <= 1,
            "{rule}: {frame:?}"
        );
        // The first box keeps its place: its top line, the highest rectangle, and some of its
        // lines are the same.
        let top = |drawn: &[Rect]| drawn.iter().map(|r| r.1).min();
        assert_eq!(top(&line), top(&frame), "{rule}");
        assert!(line.iter().any(|r| frame.contains(r)), "{rule}");
    }
}

#[test]
fn fills_the_last_paragraph_down_to_the_frame_s_bottom() {
    let line = drawn("exact", ("", FILL), FrameLastBox::ToLastLine);
    let frame = drawn("exact", ("", FILL), FrameLastBox::ToFrameBottom);
    assert_eq!((line.len(), frame.len()), (1, 1), "{line:?} {frame:?}");
    assert_eq!(
        (line[0].0, line[0].1, line[0].2),
        (frame[0].0, frame[0].1, frame[0].2)
    );
    assert!((lowest(&frame) - frame_bottom()).abs() <= 1, "{frame:?}");
}

#[test]
fn keeps_the_box_of_an_earlier_paragraph_where_it_ends() {
    let line = drawn("exact", (BOX, ""), FrameLastBox::ToLastLine);
    let frame = drawn("exact", (BOX, ""), FrameLastBox::ToFrameBottom);
    assert_ne!(line.len(), 0);
    assert_eq!(line, frame);
}
