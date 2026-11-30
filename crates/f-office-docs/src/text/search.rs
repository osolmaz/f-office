//! Search in the story text, with Unicode full case folding.

use std::collections::HashMap;

use f_office::TextStory;
use icu_casemap::CaseMapper;

use super::{StoryOffset, TextRange, Texts, text_offset};

/// A match of a search: its range, and the page where it starts, none when the viewer lacks the
/// text map of that page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) range: TextRange,
    pub(crate) page: Option<usize>,
}

/// `text` with full case folding, and each character boundary of the folded text with the
/// boundary of `text` that it comes from, from the start to the end.
fn fold(text: &str) -> (String, Vec<(usize, usize)>) {
    let mapper = CaseMapper::new();
    let mut folded = String::new();
    let mut bounds = vec![(0, 0)];
    let mut buffer = [0; 4];
    for (at, ch) in text.char_indices() {
        folded.push_str(&mapper.fold_string(ch.encode_utf8(&mut buffer)));
        bounds.push((folded.len(), at + ch.len_utf8()));
    }
    (folded, bounds)
}

/// The offset of `text` that the folded offset `folded` comes from, when a character of
/// `text` starts or ends its fold there.
fn unfolded(bounds: &[(usize, usize)], folded: usize) -> Option<usize> {
    bounds
        .binary_search_by_key(&folded, |&(at, _)| at)
        .ok()
        .and_then(|index| bounds.get(index))
        .map(|&(_, at)| at)
}

/// The lines of each paragraph of each story on the given pages: each line's page, its index in
/// the page's reading order and the end of its text.
type ReadingOrder = HashMap<(TextStory, usize), Vec<(usize, usize, u32)>>;

/// The page and the index in its reading order of the line where `range` starts.
fn line_of(order: &ReadingOrder, range: TextRange) -> Option<(usize, usize)> {
    let lines = order.get(&(range.story, range.start.paragraph))?;
    let line = lines
        .iter()
        .find(|&&(_, _, end)| range.start.offset < end)
        .or_else(|| lines.last())?;
    Some((line.0, line.1))
}

impl Texts {
    /// Each stretch of the story text where `query` stands, with Unicode full case folding,
    /// in the reading order of the pages: a match may cross lines and pages, but not
    /// paragraphs. A match on a page whose text map the viewer lacks comes after the others.
    pub(crate) fn find(&self, query: &str) -> Vec<Found> {
        let (query, _) = fold(query);
        if query.is_empty() {
            return Vec::new();
        }
        let mut found = Vec::new();
        for (story, paragraphs) in &self.stories {
            for (index, paragraph) in paragraphs.iter().enumerate() {
                let (folded, bounds) = fold(&paragraph.text);
                let at = |offset| StoryOffset {
                    paragraph: index,
                    offset: text_offset(offset),
                };
                found.extend(folded.match_indices(&query).filter_map(|(start, _)| {
                    let begin = unfolded(&bounds, start)?;
                    let end = unfolded(&bounds, start + query.len())?;
                    Some(TextRange {
                        story: *story,
                        start: at(begin),
                        end: at(end),
                    })
                }));
            }
        }
        let order = self.reading_order();
        let mut found: Vec<(Option<(usize, usize)>, TextRange)> = found
            .into_iter()
            .map(|range| (line_of(&order, range), range))
            .collect();
        found.sort_by_key(|&(line, _)| line.unwrap_or((usize::MAX, usize::MAX)));
        found
            .into_iter()
            .map(|(line, range)| Found {
                range,
                page: line.map(|(page, _)| page),
            })
            .collect()
    }

    fn reading_order(&self) -> ReadingOrder {
        let mut order = ReadingOrder::new();
        for (page, lines) in self.given_pages() {
            for (index, line) in lines.iter().enumerate() {
                order
                    .entry((line.story, line.paragraph))
                    .or_default()
                    .push((page, index, line.end));
            }
        }
        order
    }
}
