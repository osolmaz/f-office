//! The reading text of a page: the parts of its paragraphs that lie on it, in reading order, for
//! a screen reader.

use f_office::{StoryParagraph, TextStory};

use crate::text::Texts;

/// The character of an inline object in the story text, which a reader does not read.
const OBJECT: char = '\u{FFFC}';

/// A paragraph of a page's reading text (**Reading text**): the text of the lines of one
/// paragraph that lie on the page, with its outline level when it is a heading of the outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingParagraph {
    /// Its story.
    pub story: TextStory,
    /// Its index among the paragraphs of the story text.
    pub paragraph: usize,
    /// The text of its lines on the page, without the inline objects and the spaces at its ends;
    /// line breaks stay `\n` and tabs stay tabs.
    pub text: String,
    /// Its outline level, from 0 for the top level to 8, for a heading of the outline.
    pub outline_level: Option<u8>,
}

impl Texts {
    /// The reading text of `page`: for each run of the page's lines that belong to one
    /// paragraph, in the reading order of the text map, the text from the first line's start to
    /// the last line's end, with the outline level that `level` gives the paragraph. A paragraph
    /// without text is left out. Empty for a page whose text map the shell has not given.
    pub(crate) fn reading(
        &self,
        page: usize,
        level: impl Fn(&StoryParagraph) -> Option<u8>,
    ) -> Vec<ReadingParagraph> {
        let mut spans: Vec<(TextStory, usize, u32, u32)> = Vec::new();
        for line in self.lines(page) {
            match spans.last_mut() {
                Some((story, paragraph, start, end))
                    if *story == line.story && *paragraph == line.paragraph =>
                {
                    *start = (*start).min(line.start);
                    *end = (*end).max(line.text_end());
                }
                _ => spans.push((line.story, line.paragraph, line.start, line.text_end())),
            }
        }
        spans
            .into_iter()
            .filter_map(|(story, paragraph, start, end)| {
                let own = self.paragraphs(story).get(paragraph)?;
                let text = readable(own.text.get(start as usize..end as usize)?);
                (!text.is_empty()).then(|| ReadingParagraph {
                    story,
                    paragraph,
                    text,
                    outline_level: level(own),
                })
            })
            .collect()
    }
}

/// The text of `text` that a reader reads: without the inline objects and the spaces at its
/// ends.
pub(super) fn readable(text: &str) -> String {
    let text: String = text
        .chars()
        .filter(|&character| character != OBJECT)
        .collect();
    text.trim().to_owned()
}
