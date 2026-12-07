//! Whole-document text search over a laid-out document's compact text map.
//!
//! Searches every story (body, headers, footers, footnotes, endnotes, frames and text boxes)
//! without rasterizing offscreen pages, with the engine's one rule of a text search
//! ([`f_office::Document::search`]), returning page-space highlight rectangles, paragraph UTF-16
//! ranges, and surrounding snippets.

use std::collections::HashMap;

use f_office::{MatchBox, SearchQuery, StoryParagraph, TextMatch, TextStory};

/// Options controlling [`crate::Document::search`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOptions {
    /// Match exact character case when `true`; compare full Unicode case folds when `false`.
    pub case_sensitive: bool,
    /// Require word boundaries before and after each match when `true`.
    pub whole_word: bool,
    /// Optional cap on returned matches (`None` returns all matches).
    pub max_results: Option<u32>,
}

/// An axis-aligned rectangle on a page in typographic points (1/72 inch) from the top-left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageRect {
    /// Left edge in points.
    pub left: f64,
    /// Top edge in points.
    pub top: f64,
    /// Width in points.
    pub width: f64,
    /// Height in points.
    pub height: f64,
}

/// Logical text location of a match within its story paragraph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchRange {
    /// Zero-based paragraph index within the story.
    pub paragraph: u32,
    /// Start offset in UTF-16 code units within the paragraph text.
    pub start: u32,
    /// Exclusive end offset in UTF-16 code units within the paragraph text.
    pub end: u32,
    /// Stable paragraph address when the paragraph has one (for example `"p12"`).
    pub address: Option<String>,
}

/// One search hit on a page with highlight boxes, logical text range, and context snippet.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchMatch {
    /// Zero-based page index where the match starts.
    pub page: u32,
    /// Page-space highlight rectangles in points covering the match on `page`.
    pub rects: Vec<PageRect>,
    /// Paragraph index, UTF-16 offsets, and optional stable address of the match.
    pub range: SearchRange,
    /// Short surrounding excerpt from the matched paragraph.
    pub snippet: String,
}

/// Searches all laid-out stories of `doc` for `query`: the matches of
/// [`f_office::Document::search`] in the reading order of the pages, up to the limit of
/// `options`.
#[must_use]
pub(crate) fn search_document(
    doc: &f_office::Document,
    query: &str,
    options: SearchOptions,
) -> Vec<SearchMatch> {
    let limit = options.max_results.map_or(usize::MAX, |n| n as usize);
    let mut engine = f_office::SearchOptions::default();
    engine.case_sensitive = options.case_sensitive;
    engine.whole_word = options.whole_word;
    let mut stories: HashMap<TextStory, Vec<StoryParagraph>> = HashMap::new();
    (doc.search(&SearchQuery::new(query, engine)).into_iter())
        .take(limit)
        .map(|found| {
            let paragraphs = stories
                .entry(found.story)
                .or_insert_with(|| doc.story_text(found.story));
            let text = paragraphs
                .get(found.paragraph)
                .map_or("", |paragraph| paragraph.text.as_str());
            search_match(found, text)
        })
        .collect()
}

/// The search match of the engine's match `found` in the paragraph text `text`.
fn search_match(found: TextMatch, text: &str) -> SearchMatch {
    let utf16 = |byte: u32| utf16_len(text.get(..byte as usize).unwrap_or(text));
    SearchMatch {
        page: u32::try_from(found.page).unwrap_or(u32::MAX),
        rects: found.boxes.iter().map(page_rect).collect(),
        range: SearchRange {
            paragraph: u32::try_from(found.paragraph).unwrap_or(u32::MAX),
            start: utf16(found.start),
            end: utf16(found.end),
            address: found.address.as_ref().map(ToString::to_string),
        },
        snippet: found.snippet,
    }
}

/// The rectangle in points of the match box `found`.
fn page_rect(found: &MatchBox) -> PageRect {
    PageRect {
        left: found.left.points_f64(),
        top: found.top.points_f64(),
        width: found.width.points_f64(),
        height: found.height.points_f64(),
    }
}

fn utf16_len(slice: &str) -> u32 {
    u32::try_from(slice.encode_utf16().count()).unwrap_or(u32::MAX)
}
