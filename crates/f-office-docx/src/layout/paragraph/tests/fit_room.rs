//! The fit room of a paragraph: the room that the faces of its lines' fit take below its last
//! line, where they are not the faces that draw its lines.

use f_office_fonts::{FamilyName, FontId};
use f_office_units::Length;

use crate::layout::testing::{Fake, NORMAL, on_base_with, pass_on};
use crate::numbering::Numbering;
use crate::quirks::FitRoomPlace;
use crate::{ChosenFace, Fonts};

/// The family of [`TallLatin`] whose face is taller than the others.
const TALL: &str = "Tall";

/// [`Fake`] fonts whose family [`TALL`] ascends 1000 of the em's 1000 units, where every other
/// family ascends 800.
struct TallLatin;

impl Fonts for TallLatin {
    fn face(&self, family: &FamilyName, bold: bool, italic: bool) -> Option<ChosenFace> {
        let mut face = Fake.face(family, bold, italic)?;
        if family.is(TALL) {
            face.font = FontId::from_index(8);
            face.metrics.hhea_ascender = 1000;
            face.metrics.line_top = 1000;
            face.metrics.script_top = 1000;
        }
        Some(face)
    }

    fn glyph(&self, font: FontId, ch: char) -> Option<u32> {
        Fake.glyph(font, ch)
    }

    fn advance(&self, font: FontId, glyph: u32) -> Option<u16> {
        Fake.advance(font, glyph)
    }
}

/// The exact tops of the line of a paragraph of the Arabic letters `text` in lines of 1.15 and of
/// the line of the paragraph "x" after it, under `room`: the paragraph's run draws its letters in the face
/// of its complex script font, and a direction mark of `text`, which draws nothing, takes the
/// taller face of its Latin font as a character of the run.
fn tops(text: &str, room: FitRoomPlace) -> (Length, Length) {
    let body = format!(
        r#"<w:p><w:pPr><w:spacing w:before="0" w:after="0" w:line="276" w:lineRule="auto"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Plain" w:hAnsi="{TALL}" w:cs="Plain"/></w:rPr><w:t>{text}</w:t></w:r></w:p><w:p><w:r><w:t>x</w:t></w:r></w:p>"#
    );
    let (device, quirks) = on_base_with(|p| p.with_variant(room));
    let settings = crate::text::ShaperSettings::base_with(|p| p.with_variant(room));
    let pass = pass_on(
        &body,
        (NORMAL, None),
        None,
        Numbering::default(),
        (device, quirks, crate::layout::EarlierPass::default()),
        &(&TallLatin as &dyn Fonts, settings),
    );
    (pass.lines[0].top, pass.lines[1].top)
}

#[test]
fn a_direction_mark_in_a_taller_face_than_its_line_lowers_what_comes_after_its_paragraph() {
    let marked = "\u{0628}\u{0628}\u{200F}\u{0628}";
    let (line, after) = tops(marked, FitRoomPlace::BelowParagraph);
    let (kept_line, kept_after) = tops(marked, FitRoomPlace::Ignored);
    // The line keeps its place: the faces that draw it give its height.
    assert_eq!(line, kept_line);
    // The paragraph after it lies lower by the room by which the mark's face, 200 units of the
    // em taller, makes the line of 1.15 taller: 10 pt × 0.2 × 1.15 = 2.3 pt.
    let room = (after - kept_after).units();
    let expected = 23 * Length::UNITS_PER_POINT / 10;
    assert!(
        (room - expected).abs() <= Length::UNITS_PER_POINT / 100,
        "{room} half-EMUs"
    );
    // Without the mark, nothing takes the taller face, and no room comes below the paragraph.
    let plain = "\u{0628}\u{0628}\u{0628}";
    assert_eq!(
        tops(plain, FitRoomPlace::BelowParagraph),
        tops(plain, FitRoomPlace::Ignored)
    );
}
