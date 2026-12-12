//! The fonts that a document asks for and that the caller lacks (**Font need**): those of its
//! text, which a scan finds without fonts and without a layout, and those that its layout with
//! the caller's fonts looks for, which can name more, such as a family in which the layout looks
//! for a character that a run's font lacks.

use f_office_fonts::FamilyName;

use crate::{
    Document, Error, FontDatabase, MarkupMode, Options, PreparedDocument, Warning, Warnings,
};

/// A font that a document asks for and that the caller's fonts lack, for its text or for a piece
/// without text that sets a line's height, such as a paragraph mark: the family that the
/// document names and the families that the target tries for it, in order. A caller that adds a
/// face of the first of them that it can get has the text drawn and the lines laid out as with
/// all its fonts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub struct FontNeed {
    /// The family that the text asks for, none for text that names no font.
    pub family: Option<String>,
    /// The families that the layout tries for the text, in order, the asked family among them.
    pub tried: Vec<String>,
}

impl FontNeed {
    /// The need of the family `family`, for which the layout tries `tried`.
    #[must_use]
    pub const fn new(family: Option<String>, tried: Vec<String>) -> Self {
        Self { family, tried }
    }

    /// Whether `fonts` has a face of one of the families that the layout tries for the need, so
    /// that the layout finds one.
    fn met_by(&self, fonts: &FontDatabase) -> bool {
        (self.tried.iter()).any(|family| {
            fonts
                .query(&FamilyName::new(family.as_str()), false, false)
                .is_some()
        })
    }
}

/// The fonts that the warnings `warnings` of a layout say the document lacks, each once, in the
/// order of the warnings: each font of which the layout found no face, and each font whose text
/// it left out for want of one.
#[must_use]
pub fn font_needs(warnings: &Warnings) -> Vec<FontNeed> {
    let mut needs = Vec::new();
    for (warning, _) in warnings.iter() {
        let Warning::Docx(
            f_office_docx::Warning::TextNotDrawn { asked, tried }
            | f_office_docx::Warning::FontNotFound { asked, tried },
        ) = warning
        else {
            continue;
        };
        let need = FontNeed::new(
            asked.as_ref().map(ToString::to_string),
            tried.iter().map(ToString::to_string).collect(),
        );
        if !needs.contains(&need) {
            needs.push(need);
        }
    }
    needs
}

impl Document {
    /// The fonts that the layout of `docx` under `options` looks for, in any markup mode, and
    /// that `fonts` lacks, each once, in two steps, as a caller that fetches fonts takes them.
    /// First the fonts that the text asks for and of which `fonts` has no face, as
    /// [`PreparedDocument::font_needs`] finds them without a layout. When `fonts` has a face of
    /// each, the fonts that a layout with `fonts` in all markup looks for and lacks, which can
    /// name more, such as a family in which the layout looks for a character that a run's font
    /// lacks; all markup shows every text that another mode shows. A caller adds a face of each
    /// need that it can get and asks again, until the needs name no family that it has not
    /// tried.
    ///
    /// # Errors
    ///
    /// Returns an error when the file is not a readable DOCX package or its content cannot be
    /// laid out, as [`Document::open`] does.
    pub fn fonts_lacking(
        docx: &[u8],
        fonts: &FontDatabase,
        options: &Options,
    ) -> Result<Vec<FontNeed>, Error> {
        let asked = PreparedDocument::open(docx, options)?.font_needs();
        let lacking: Vec<FontNeed> = (asked.into_iter())
            .filter(|need| !need.met_by(fonts))
            .collect();
        if !lacking.is_empty() {
            return Ok(lacking);
        }
        let mut all_markup = options.clone();
        all_markup.markup_mode = MarkupMode::AllMarkup;
        let laid = Self::open(docx, fonts, &all_markup)?;
        Ok(font_needs(&laid.warnings))
    }
}
