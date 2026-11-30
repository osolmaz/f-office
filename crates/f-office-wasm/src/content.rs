//! What a viewer reads from a document besides its drawn pages: the fonts that its text asks
//! for, the text runs of a page and the outline of its headings.

use std::ops::Range;

use f_office::{Address, Length, Page, TextBlock, TextBlockKind, Warning, Warnings};
use f_office_fonts::FontDb;
use f_office_paint::{GlyphRun, Painted};

/// A font that a document asks for and that the fonts lack, for its text or for a piece without
/// text that sets a line's height, such as a paragraph mark: the family that the document names
/// and the families that the target tries for it, in order. A caller that adds a face of the
/// first of them that it has gets the text drawn and the lines laid out as with all its fonts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontNeed {
    /// The family that the text asks for, none for text that names no font.
    pub family: Option<String>,
    /// The families that the layout tries for the text, in order, the asked family among them.
    pub tried: Vec<String>,
}

/// The fonts that `warnings` say the document lacks, each once, in the order of the warnings.
pub(crate) fn font_needs(warnings: &Warnings) -> Vec<FontNeed> {
    let mut needs = Vec::new();
    for (warning, _) in warnings.iter() {
        let Warning::Docx(
            f_office::docx::Warning::TextNotDrawn { asked, tried }
            | f_office::docx::Warning::FontNotFound { asked, tried },
        ) = warning
        else {
            continue;
        };
        let need = FontNeed {
            family: asked.as_ref().map(ToString::to_string),
            tried: tried.iter().map(ToString::to_string).collect(),
        };
        if !needs.contains(&need) {
            needs.push(need);
        }
    }
    needs
}

/// One glyph of a [`TextRun`]: the left edge and the advance of its cell, and the bytes of the
/// run's text that it shows.
#[derive(Clone, Debug, PartialEq)]
pub struct RunGlyph {
    /// The left edge of the glyph's cell, its origin, in points from the page's left edge.
    pub left: f64,
    /// The glyph's advance in points.
    pub width: f64,
    /// The byte range of the run's text that the glyph shows.
    pub text: Range<usize>,
}

/// A run of upright text on a page, for a text layer: its text, its font size, the box of its
/// glyphs' cells from the ascender to the descender of its font, and its glyphs.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// The text that the glyphs show.
    pub text: String,
    /// The font size in points.
    pub size: f64,
    /// The left edge of the box, in points from the page's left edge.
    pub left: f64,
    /// The top edge of the box, in points from the page's top edge.
    pub top: f64,
    /// The width of the box in points.
    pub width: f64,
    /// The height of the box in points.
    pub height: f64,
    /// The baseline, in points from the page's top edge.
    pub baseline: f64,
    /// The glyphs in the order of the text.
    pub glyphs: Vec<RunGlyph>,
}

impl TextRun {
    /// The end of each glyph's text, counted in UTF-16 code units from the start of the run's
    /// text, as JavaScript counts the characters of a string.
    #[must_use]
    pub fn utf16_ends(&self) -> Vec<u32> {
        let units = |end: usize| {
            let head = self.text.get(..end).unwrap_or(&self.text);
            u32::try_from(head.encode_utf16().count()).unwrap_or(u32::MAX)
        };
        self.glyphs
            .iter()
            .map(|glyph| units(glyph.text.end))
            .collect()
    }
}

/// The text runs of `page` in painting order. A turned run, a run without glyphs and a run
/// whose font `fonts` does not have are left out.
pub(crate) fn text_runs(page: &Page, fonts: &FontDb) -> Vec<TextRun> {
    page.painted()
        .into_iter()
        .filter_map(|item| match item {
            Painted::Glyphs(run) => text_run(run, fonts),
            _ => None,
        })
        .collect()
}

/// The text run of `run`, as [`text_runs`] gives it.
fn text_run(run: &GlyphRun, fonts: &FontDb) -> Option<TextRun> {
    if run.turn.is_some() {
        return None;
    }
    let metrics = fonts.metrics(run.font)?;
    let size = points(run.size);
    let scale = size / f64::from(metrics.units_per_em);
    let glyphs: Vec<RunGlyph> = run
        .glyphs
        .iter()
        .map(|glyph| RunGlyph {
            left: points(glyph.x),
            width: f64::from(fonts.advance(run.font, glyph.id).unwrap_or(0)) * scale,
            text: run.glyph_range(glyph).unwrap_or(0..0),
        })
        .collect();
    let baseline = points(run.glyphs.first()?.y);
    let left = glyphs
        .iter()
        .map(|glyph| glyph.left)
        .fold(f64::INFINITY, f64::min);
    let right = glyphs
        .iter()
        .map(|glyph| glyph.left + glyph.width)
        .fold(f64::NEG_INFINITY, f64::max);
    let top = baseline - f64::from(metrics.hhea.ascender) * scale;
    let bottom = baseline - f64::from(metrics.hhea.descender) * scale;
    Some(TextRun {
        text: run.text.clone(),
        size,
        left,
        top,
        width: right - left,
        height: bottom - top,
        baseline,
        glyphs,
    })
}

/// A heading of the document's outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineEntry {
    /// The heading's level, from 0 for the top level to 8: the level that the body's table of
    /// contents gives it when the outline follows that table, else its outline level.
    pub level: u8,
    /// The heading's text on one line: each tab and line break as a space, without the spaces
    /// at its ends.
    pub text: String,
    /// The index of the page of its first line, counted from 0.
    pub page: u32,
    /// The address of its paragraph in the body, which the story text of the body gives too.
    pub address: Address,
}

/// The headings of `blocks` in the order of the document, each with a line on a page and a text
/// that is not empty: the paragraphs that the body's table of contents lists, at the level that
/// it gives them ([`TextBlock::toc_level`]), or, when it lists none, the paragraphs with an
/// outline level.
pub(crate) fn outline(blocks: &[TextBlock]) -> Vec<OutlineEntry> {
    let by_toc = blocks.iter().any(|block| block.toc_level.is_some());
    blocks
        .iter()
        .filter_map(|block| {
            let level = if by_toc {
                block.toc_level
            } else {
                block.outline_level
            }?;
            let TextBlockKind::Paragraph { text, .. } = &block.kind else {
                return None;
            };
            let text = text.replace(['\t', '\n'], " ").trim().to_owned();
            let page = *block.page_indices.as_ref()?.start();
            (!text.is_empty()).then(|| OutlineEntry {
                level,
                text,
                page: u32::try_from(page).unwrap_or(u32::MAX),
                address: block.address.clone(),
            })
        })
        .collect()
}

/// The first page of the block of `blocks` whose address is the longest start of `address`,
/// among those on a page.
pub(crate) fn paragraph_page(blocks: &[TextBlock], address: &Address) -> Option<u32> {
    let steps = address.steps();
    blocks
        .iter()
        .filter(|block| steps.starts_with(block.address.steps()))
        .filter_map(|block| {
            Some((
                block.address.steps().len(),
                *block.page_indices.as_ref()?.start(),
            ))
        })
        .max_by_key(|(length, _)| *length)
        .map(|(_, page)| u32::try_from(page).unwrap_or(u32::MAX))
}

/// The width and the height of `page` in points.
pub(crate) fn page_points(page: &Page) -> (f64, f64) {
    (points(page.width()), points(page.height()))
}

/// Converts a length to points.
#[expect(
    clippy::cast_precision_loss,
    reason = "page coordinates stay far below 2^53 half-EMUs, so the conversion is exact"
)]
pub(crate) fn points(length: Length) -> f64 {
    length.units() as f64 / Length::UNITS_PER_POINT as f64
}

#[cfg(test)]
mod tests;
