//! Hyphenation points of words.
//!
//! A point is a place inside a word where a line may end with a hyphen, given as the number of
//! letters before it. [`points`] gives the points of a word in a [`Language`]: from the
//! language's list of words with their points when the word is in it, and else from the
//! language's hyphenation patterns (Liang's method). A list holds the points that leave at
//! least [`LISTED_BEFORE`] letters before them and [`LISTED_AFTER`] after them; the patterns give
//! a listed word's points nearer its edges. The fewest letters that a point leaves before and
//! after it are the caller's rule.
//!
//! The patterns are files of the hyph-utf8 project under the MIT licence, each with its
//! copyright and licence notice, in the crate's folder `data`: British English
//! (`hyph-en-gb.tex`) for every English, French (`hyph-fr.tex`) and Spanish (`hyph-es.tex`).
//! The lists (`words-en.txt`, `words-fr.txt`, `words-es.txt`) hold the points that Word for
//! Windows gives words of general word lists, for the words where they differ from those of the
//! patterns: one word a line, with a hyphen at each point.

mod liang;

use std::collections::HashMap;
use std::sync::OnceLock;

use liang::{Patterns, split_marked};

/// The fewest letters before a point that the lists cover: the points of a listed word that
/// leave fewer letters before them come from the patterns.
pub const LISTED_BEFORE: usize = 2;

/// The fewest letters after a point that the lists cover: the points of a listed word that
/// leave fewer letters after them come from the patterns.
pub const LISTED_AFTER: usize = 3;

/// A language with hyphenation patterns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Language {
    /// English, of every region.
    English,
    /// French, of every region.
    French,
    /// Spanish, of every region.
    Spanish,
}

impl Language {
    /// The language of a language tag such as `en-US`, by its primary subtag, in any case;
    /// `None` for a language without patterns.
    #[must_use]
    pub fn of_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_']).next().unwrap_or_default();
        match primary.to_ascii_lowercase().as_str() {
            "en" => Some(Self::English),
            "fr" => Some(Self::French),
            "es" => Some(Self::Spanish),
            _ => None,
        }
    }

    /// The language's patterns and list, read once.
    fn tables(self) -> &'static Tables {
        static ENGLISH: OnceLock<Tables> = OnceLock::new();
        static FRENCH: OnceLock<Tables> = OnceLock::new();
        static SPANISH: OnceLock<Tables> = OnceLock::new();
        let (cell, patterns, list) = match self {
            Self::English => (
                &ENGLISH,
                include_str!("../data/hyph-en-gb.tex"),
                include_str!("../data/words-en.txt"),
            ),
            Self::French => (
                &FRENCH,
                include_str!("../data/hyph-fr.tex"),
                include_str!("../data/words-fr.txt"),
            ),
            Self::Spanish => (
                &SPANISH,
                include_str!("../data/hyph-es.tex"),
                include_str!("../data/words-es.txt"),
            ),
        };
        cell.get_or_init(|| Tables {
            patterns: Patterns::read(patterns),
            listed: read_list(list),
        })
    }
}

/// The patterns and the list of one language.
struct Tables {
    patterns: Patterns,
    listed: HashMap<Box<str>, Box<[usize]>>,
}

impl Tables {
    /// The points of `word`, a word of lowercase letters, as [`points`] gives them.
    fn points(&self, word: &str) -> Vec<usize> {
        let patterns = self.patterns.points(word);
        let Some(listed) = self.listed.get(word) else {
            return patterns;
        };
        let letters = word.chars().count();
        let mut points = listed.to_vec();
        points.extend(
            patterns
                .into_iter()
                .filter(|point| !listed_range(*point, letters)),
        );
        points.sort_unstable();
        points
    }
}

/// Whether a point after `point` of a word's `letters` letters lies in the range that the lists
/// cover.
const fn listed_range(point: usize, letters: usize) -> bool {
    point >= LISTED_BEFORE && point + LISTED_AFTER <= letters
}

/// The words of a list with their points: one word a line, with a hyphen at each point; a line
/// that starts with `#` is a comment.
fn read_list(text: &str) -> HashMap<Box<str>, Box<[usize]>> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (word, points) = split_marked(line, '-');
            (word.into(), points.into())
        })
        .collect()
}

/// The points of `word`, a word of letters, in `language`, as the numbers of letters before
/// them, in increasing order, from 1 letter before to 1 letter after: the caller keeps those
/// that leave enough letters on each side. The word counts in lower case; a word whose lower
/// case has another number of letters has no points.
#[must_use]
pub fn points(language: Language, word: &str) -> Vec<usize> {
    let lower = word.to_lowercase();
    if lower.chars().count() != word.chars().count() {
        return Vec::new();
    }
    language.tables().points(&lower)
}

/// The points that the patterns of `language` alone give `word`, a word of letters, in the
/// range that the lists cover: those that leave at least [`LISTED_BEFORE`] letters before them
/// and [`LISTED_AFTER`] after them.
#[must_use]
pub fn pattern_points(language: Language, word: &str) -> Vec<usize> {
    let lower = word.to_lowercase();
    let letters = lower.chars().count();
    if letters != word.chars().count() {
        return Vec::new();
    }
    let mut points = language.tables().patterns.points(&lower);
    points.retain(|point| listed_range(*point, letters));
    points
}

#[cfg(test)]
mod tests {
    use super::{Language, Patterns, Tables, pattern_points, points, read_list};

    #[test]
    fn tags_give_their_language() {
        assert_eq!(Language::of_tag("en-US"), Some(Language::English));
        assert_eq!(Language::of_tag("FR-ch"), Some(Language::French));
        assert_eq!(Language::of_tag("es"), Some(Language::Spanish));
        assert_eq!(Language::of_tag("de-DE"), None);
    }

    #[test]
    fn a_list_gives_each_word_its_points() {
        let listed = read_list("# a comment\nab-bey\nabdominal\n\nmanoeu-vra-bil-ity\n");
        assert_eq!(listed.get("abbey").map(|p| p.to_vec()), Some(vec![2]));
        assert_eq!(listed.get("abdominal").map(|p| p.to_vec()), Some(vec![]));
        assert_eq!(
            listed.get("manoeuvrability").map(|p| p.to_vec()),
            Some(vec![6, 9, 12])
        );
    }

    #[test]
    fn a_listed_word_takes_the_patterns_points_only_near_its_end() {
        let tables = Tables {
            patterns: Patterns::read(
                "% hyphenmins:\n%     typesetting:\n%         left: 2\n%         right: 2\n\
                 \\patterns{\n1ba 1ca\n}\n",
            ),
            listed: read_list("xxba-xxba\n"),
        };
        // The patterns give 2 and 6 to both words; the list gives the listed word its own
        // point 4, and the pattern's point 6 leaves only 2 letters after it.
        assert_eq!(tables.points("xxcaxxba"), vec![2, 6]);
        assert_eq!(tables.points("xxbaxxba"), vec![4, 6]);
    }

    #[test]
    fn every_language_reads_its_patterns() {
        for language in [Language::English, Language::French, Language::Spanish] {
            let tables = language.tables();
            assert!(tables.patterns.has_patterns(), "{language:?}");
        }
        // A capital counts as its lower case, and a word out of the list takes the patterns'
        // points.
        assert_eq!(
            points(Language::English, "Hyphenation"),
            points(Language::English, "hyphenation")
        );
        assert_eq!(
            points(Language::English, "zzhyphenation"),
            pattern_points(Language::English, "zzhyphenation")
        );
    }
}
