//! Liang's hyphenation patterns, in the TeX form of the hyph-utf8 files.
//!
//! A pattern is a string of letters with a digit between some of them, such as `1ba` or
//! `.ach4`; a dot stands for the edge of a word. For a word, every pattern that matches a part of
//! the word, with the dots around the word, gives its digits to the places between the letters,
//! and each place keeps the highest digit that it gets. A place with an odd digit is a point. The
//! file's exceptions give the points of single words in place of the patterns. The fewest letters
//! before and after a point are the caller's: the file's own header names those of TeX.

use std::collections::HashMap;

/// The patterns and exceptions of one file.
#[derive(Debug, Default)]
pub(crate) struct Patterns {
    /// The digits of each pattern by its letters: one digit for each place, from the place
    /// before the first letter to the place after the last.
    values: HashMap<Box<str>, Box<[u8]>>,
    /// The points of the words of the exceptions.
    exceptions: HashMap<Box<str>, Box<[usize]>>,
    /// The most letters of a pattern, dots counted.
    longest: usize,
}

impl Patterns {
    /// Reads the text of a hyph-utf8 file: the patterns from `\patterns{...}` and the
    /// exceptions, words with a hyphen at each point, from `\hyphenation{...}`. A `%` starts a
    /// comment that runs to the end of its line.
    pub(crate) fn read(text: &str) -> Self {
        Self::read_with_exceptions(text, "")
    }

    /// Reads the patterns and exceptions of `text` and overlays any `\hyphenation{...}` exceptions
    /// from `extra_exceptions` (used by languages such as Norwegian Bokmål and Nynorsk that share
    /// a common base pattern file).
    pub(crate) fn read_with_exceptions(text: &str, extra_exceptions: &str) -> Self {
        let mut patterns = Self::default();
        for pattern in group(text, "patterns") {
            let (letters, digits) = split_pattern(pattern);
            patterns.longest = patterns.longest.max(letters.chars().count());
            patterns.values.insert(letters.into(), digits.into());
        }
        for source in [text, extra_exceptions] {
            for word in group(source, "hyphenation") {
                let (letters, points) = split_marked(word, '-');
                patterns
                    .exceptions
                    .insert(letters.to_lowercase().into(), points.into());
            }
        }
        patterns
    }

    /// Whether the file gave no patterns at all.
    pub(crate) fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The points of `word`, a word of lowercase letters, as the numbers of letters before them,
    /// in increasing order, from 1 letter before to 1 letter after.
    pub(crate) fn points(&self, word: &str) -> Vec<usize> {
        let letters = word.chars().count();
        if let Some(points) = self.exceptions.get(word) {
            return points
                .iter()
                .copied()
                .filter(|p| (1..letters).contains(p))
                .collect();
        }
        let framed: Vec<char> = std::iter::once('.')
            .chain(word.chars())
            .chain(std::iter::once('.'))
            .collect();
        let mut places = vec![0_u8; framed.len() + 1];
        let mut key = String::new();
        for start in 0..framed.len() {
            for end in start + 1..=framed.len().min(start + self.longest) {
                key.clear();
                key.extend(framed.get(start..end).into_iter().flatten());
                let Some(digits) = self.values.get(key.as_str()) else {
                    continue;
                };
                for (place, digit) in places.iter_mut().skip(start).zip(digits.iter()) {
                    *place = (*place).max(*digit);
                }
            }
        }
        // The place after `point` letters of the word comes after the dot and those letters.
        (1..letters)
            .filter(|point| places.get(point + 1).is_some_and(|digit| digit % 2 == 1))
            .collect()
    }
}

/// The words of the group `\name{...}` of `text`, comments left out.
fn group<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let opening = format!("\\{name}{{");
    let Some(start) = text.find(&opening).map(|at| at + opening.len()) else {
        return Vec::new();
    };
    let body = text.get(start..).unwrap_or_default();
    let mut words = Vec::new();
    for line in body.lines() {
        let code = line.split('%').next().unwrap_or_default();
        let (code, closed) = match code.split_once('}') {
            Some((code, _)) => (code, true),
            None => (code, false),
        };
        words.extend(code.split_whitespace());
        if closed {
            break;
        }
    }
    words
}

/// The letters of a pattern and the digit of each place between them.
fn split_pattern(pattern: &str) -> (String, Vec<u8>) {
    let mut letters = String::new();
    let mut digits = vec![0_u8];
    for ch in pattern.chars() {
        if let Some(digit) = ch.to_digit(10).and_then(|digit| u8::try_from(digit).ok()) {
            if let Some(last) = digits.last_mut() {
                *last = digit;
            }
        } else {
            letters.push(ch);
            digits.push(0);
        }
    }
    (letters, digits)
}

/// The letters of a word with `mark` at each point, and its points.
pub(crate) fn split_marked(word: &str, mark: char) -> (String, Vec<usize>) {
    let mut letters = String::new();
    let mut points = Vec::new();
    let mut count = 0;
    for ch in word.chars() {
        if ch == mark {
            points.push(count);
        } else {
            letters.push(ch);
            count += 1;
        }
    }
    (letters, points)
}

#[cfg(test)]
mod tests {
    use super::{Patterns, split_marked};

    const FILE: &str = "% hyphenmins:\n%     typesetting:\n%         left: 2\n%         right: 2\n\
                        %     generation:\n%         left: 1\n%         right: 1\n\
                        \\patterns{ % the patterns\n1ba\nab3c .ex2 % a comment\n4cd\n}\n\
                        \\hyphenation{\nta-ble-ware\n}\n";

    #[test]
    fn the_highest_digit_of_a_place_decides() {
        let patterns = Patterns::read(FILE);
        // `1ba` gives a point before each `ba` but the first, `ab3c` one after `ab`.
        assert_eq!(patterns.points("xxbaxx"), vec![2]);
        assert_eq!(patterns.points("xxabcxx"), vec![4]);
        // `4cd` takes the point of `ab3c` back.
        assert_eq!(patterns.points("xxabcdxx"), Vec::<usize>::new());
    }

    #[test]
    fn every_place_counts_and_exceptions_win() {
        let patterns = Patterns::read(FILE);
        // The point before `ba` leaves one letter before it; the caller decides on it.
        assert_eq!(patterns.points("xbaxx"), vec![1]);
        assert_eq!(patterns.points("tableware"), vec![2, 5]);
    }

    #[test]
    fn marked_words_give_their_points() {
        assert_eq!(
            split_marked("ab-dom-i-nal", '-'),
            ("abdominal".to_owned(), vec![2, 5, 6])
        );
    }
}
