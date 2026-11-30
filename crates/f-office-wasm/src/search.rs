//! Whole-document text search over a laid-out document's compact text map.
//!
//! Searches every story (body, headers, footers, footnotes, endnotes, frames and text boxes)
//! without rasterizing offscreen pages, returning lightweight page-space highlight rectangles,
//! paragraph UTF-16 ranges, and surrounding snippets.

use std::collections::{HashMap, HashSet};

use f_office::{Length, LineTurn, TextLine, TextStory};
use f_office_paint::Turn;

/// Compact per-paragraph index of `(page, line)` entries across all stories.
type ParagraphLines = HashMap<(TextStory, usize), Vec<(u32, TextLine)>>;

/// Maximum context characters kept on each side of a match in [`SearchMatch::snippet`].
const SNIPPET_CONTEXT_CHARS: usize = 36;

/// Options controlling [`crate::Document::search`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchOptions {
    /// Match exact character case when `true`; ignore Unicode case when `false`.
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

/// Searches all laid-out stories of `doc` for `query` using the compact text map.
#[must_use]
pub(crate) fn search_document(
    doc: &f_office::Document,
    query: &str,
    options: SearchOptions,
) -> Vec<SearchMatch> {
    let limit = options.max_results.map_or(usize::MAX, |n| n as usize);
    if query.is_empty() || limit == 0 || doc.page_count() == 0 {
        return Vec::new();
    }

    let page_indices: Vec<usize> = (0..doc.page_count()).collect();
    let page_maps = doc.text_maps(&page_indices);
    let (stories, lines_by_para) = index_lines(page_maps);
    let needle = if options.case_sensitive {
        query.to_owned()
    } else {
        query.to_lowercase()
    };

    let mut matches = Vec::new();
    for story in stories {
        let paragraphs = doc.story_text(story);
        for (para_idx, para) in paragraphs.iter().enumerate() {
            let Some(lines) = lines_by_para.get(&(story, para_idx)) else {
                continue;
            };
            let address = para.address.as_ref().map(ToString::to_string);
            for (start_byte, end_byte) in find_byte_matches(&para.text, &needle, options) {
                if let Some(hit) = build_match(
                    &para.text,
                    para_idx,
                    address.as_deref(),
                    (start_byte, end_byte),
                    lines,
                ) {
                    matches.push(hit);
                    if matches.len() >= limit {
                        return matches;
                    }
                }
            }
        }
    }
    matches
}

/// Groups page text lines by `(story, paragraph)` while preserving story reading order.
fn index_lines(page_maps: Vec<Vec<TextLine>>) -> (Vec<TextStory>, ParagraphLines) {
    let mut stories = Vec::new();
    let mut seen_stories = HashSet::new();
    let mut by_para: ParagraphLines = HashMap::new();

    for (page_idx, lines) in page_maps.into_iter().enumerate() {
        let page = u32::try_from(page_idx).unwrap_or(u32::MAX);
        for line in lines {
            if seen_stories.insert(line.story) {
                stories.push(line.story);
            }
            by_para
                .entry((line.story, line.paragraph))
                .or_default()
                .push((page, line));
        }
    }
    (stories, by_para)
}

/// Finds non-overlapping UTF-8 byte ranges in `haystack` matching `needle`.
fn find_byte_matches(haystack: &str, needle: &str, options: SearchOptions) -> Vec<(usize, usize)> {
    if needle.is_empty() || haystack.is_empty() {
        return Vec::new();
    }
    if options.case_sensitive {
        find_exact_matches(haystack, needle, options.whole_word)
    } else {
        find_folded_matches(haystack, needle, options.whole_word)
    }
}

fn find_exact_matches(haystack: &str, needle: &str, whole_word: bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = haystack[cursor..].find(needle) {
        let start = cursor + rel;
        let end = start + needle.len();
        if !whole_word || is_whole_word(haystack, start, end) {
            out.push((start, end));
            cursor = end;
        } else {
            cursor = next_char_boundary(haystack, start);
        }
    }
    out
}

/// Case-insensitive search mapping lowered byte offsets back to valid UTF-8 offsets in `haystack`.
fn find_folded_matches(
    haystack: &str,
    lowered_needle: &str,
    whole_word: bool,
) -> Vec<(usize, usize)> {
    let mut lowered = String::with_capacity(haystack.len());
    let mut orig_start_at_byte: Vec<usize> = Vec::with_capacity(haystack.len() + 1);
    let mut orig_end_at_byte: Vec<usize> = Vec::with_capacity(haystack.len() + 1);

    for (orig_start, ch) in haystack.char_indices() {
        let orig_end = orig_start + ch.len_utf8();
        for lower_ch in ch.to_lowercase() {
            let before = lowered.len();
            lowered.push(lower_ch);
            for _ in before..lowered.len() {
                orig_start_at_byte.push(orig_start);
                orig_end_at_byte.push(orig_end);
            }
        }
    }

    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = lowered.get(cursor..).and_then(|s| s.find(lowered_needle)) {
        let l_start = cursor + rel;
        let l_end = l_start + lowered_needle.len();
        if let (Some(&start), Some(&end)) = (
            orig_start_at_byte.get(l_start),
            l_end.checked_sub(1).and_then(|i| orig_end_at_byte.get(i)),
        ) && (!whole_word || is_whole_word(haystack, start, end))
        {
            out.push((start, end));
            cursor = l_end;
            continue;
        }
        cursor = next_char_boundary(&lowered, l_start);
    }
    out
}

fn next_char_boundary(text: &str, at: usize) -> usize {
    text[at..]
        .chars()
        .next()
        .map_or(text.len(), |ch| at + ch.len_utf8())
}

fn is_whole_word(text: &str, start: usize, end: usize) -> bool {
    let before_ok = text[..start]
        .chars()
        .next_back()
        .is_none_or(|ch| !is_word_char(ch));
    let after_ok = text[end..]
        .chars()
        .next()
        .is_none_or(|ch| !is_word_char(ch));
    before_ok && after_ok
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

/// Builds a [`SearchMatch`] for one byte range in `para_text` against its laid-out lines.
fn build_match(
    para_text: &str,
    para_idx: usize,
    address: Option<&str>,
    (start_byte, end_byte): (usize, usize),
    lines: &[(u32, TextLine)],
) -> Option<SearchMatch> {
    let match_start = u32::try_from(start_byte).unwrap_or(u32::MAX);
    let match_end = u32::try_from(end_byte).unwrap_or(u32::MAX);

    let mut target_page: Option<u32> = None;
    let mut rects = Vec::new();
    for (page, line) in lines {
        if line.end <= match_start || line.start >= match_end {
            continue;
        }
        let first_page = *target_page.get_or_insert(*page);
        if *page != first_page {
            continue;
        }
        if let Some(rect) = line_match_rect(line, match_start, match_end) {
            rects.push(rect);
        }
    }
    let page = target_page?;
    let start_utf16 = utf16_len(para_text.get(..start_byte).unwrap_or(para_text));
    let end_utf16 = utf16_len(para_text.get(..end_byte).unwrap_or(para_text));
    Some(SearchMatch {
        page,
        rects,
        range: SearchRange {
            paragraph: u32::try_from(para_idx).unwrap_or(u32::MAX),
            start: start_utf16,
            end: end_utf16,
            address: address.map(ToOwned::to_owned),
        },
        snippet: build_snippet(para_text, start_byte, end_byte),
    })
}

/// Computes the page-space highlight box for `[match_start, match_end)` on `line`.
fn line_match_rect(line: &TextLine, match_start: u32, match_end: u32) -> Option<PageRect> {
    let mut min_left = f64::INFINITY;
    let mut max_right = f64::NEG_INFINITY;
    for cluster in &line.clusters {
        if cluster.end <= match_start || cluster.start >= match_end {
            continue;
        }
        let c_left = points(cluster.left).min(points(cluster.right));
        let c_right = points(cluster.left).max(points(cluster.right));
        min_left = min_left.min(c_left);
        max_right = max_right.max(c_right);
    }
    if !min_left.is_finite() || !max_right.is_finite() {
        return None;
    }
    let top = points(line.top);
    let height = points(line.height).max(0.0);
    let width = (max_right - min_left).max(0.0);
    Some(match line.turn {
        Some(turn) => turned_rect(min_left, top, width, height, turn),
        None => PageRect {
            left: min_left,
            top,
            width,
            height,
        },
    })
}

/// Maps an upright rectangle in a turned frame onto its axis-aligned page bounding box.
fn turned_rect(left: f64, top: f64, width: f64, height: f64, turn: LineTurn) -> PageRect {
    let fx = points(turn.from.0);
    let fy = points(turn.from.1);
    let tx = points(turn.to.0);
    let ty = points(turn.to.1);
    let scale = f64::from(Turn::SCALE);
    let xx = f64::from(turn.turn.xx) / scale;
    let yx = f64::from(turn.turn.yx) / scale;
    let xy = f64::from(turn.turn.xy) / scale;
    let yy = f64::from(turn.turn.yy) / scale;

    let corners = [
        (left, top),
        (left + width, top),
        (left, top + height),
        (left + width, top + height),
    ];
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for (x, y) in corners {
        let dx = x - fx;
        let dy = y - fy;
        let px = tx + dx * xx + dy * xy;
        let py = ty + dx * yx + dy * yy;
        min_x = min_x.min(px);
        max_x = max_x.max(px);
        min_y = min_y.min(py);
        max_y = max_y.max(py);
    }
    PageRect {
        left: min_x,
        top: min_y,
        width: (max_x - min_x).max(0.0),
        height: (max_y - min_y).max(0.0),
    }
}

/// Builds a concise single-line context snippet around `[start_byte, end_byte)`.
fn build_snippet(text: &str, start_byte: usize, end_byte: usize) -> String {
    let prefix = text.get(..start_byte).unwrap_or("");
    let prefix_chars: Vec<(usize, char)> = prefix.char_indices().collect();
    let clip_start = prefix_chars
        .len()
        .checked_sub(SNIPPET_CONTEXT_CHARS)
        .and_then(|i| prefix_chars.get(i))
        .map_or(0, |&(offset, _)| offset);
    let clipped_prefix = clip_start > 0;

    let suffix = text.get(end_byte..).unwrap_or("");
    let mut clip_end = text.len();
    let mut clipped_suffix = false;
    for (count, (rel, _)) in suffix.char_indices().enumerate() {
        if count >= SNIPPET_CONTEXT_CHARS {
            clip_end = end_byte + rel;
            clipped_suffix = true;
            break;
        }
    }

    let slice = text.get(clip_start..clip_end).unwrap_or(text);
    let cleaned = normalize_snippet_whitespace(slice);
    let mut out = String::with_capacity(cleaned.len() + 6);
    if clipped_prefix {
        out.push('…');
    }
    out.push_str(&cleaned);
    if clipped_suffix {
        out.push('…');
    }
    out
}

fn normalize_snippet_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut last_space = false;
    for ch in input.chars() {
        let is_blank = ch.is_whitespace() || ch == '\u{FFFC}';
        if is_blank {
            if !last_space && !out.is_empty() {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(ch);
            last_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn utf16_len(slice: &str) -> u32 {
    u32::try_from(slice.encode_utf16().count()).unwrap_or(u32::MAX)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "page coordinates stay far below 2^53 half-EMUs, so the conversion is exact"
)]
fn points(length: Length) -> f64 {
    length.units() as f64 / Length::UNITS_PER_POINT as f64
}
