//! The patterns of the schemas' simple types: the part of the regular expressions of XML
//! Schema that they use (characters, escapes, character classes with ranges, groups,
//! alternatives and quantifiers), matched against the whole value. The matcher follows the sets
//! of places that the pattern can reach, so its work grows with the length of the value times
//! the size of the pattern, never more.

use std::collections::BTreeSet;

/// One item of a sequence: what it matches and how often.
#[derive(Debug, PartialEq)]
struct Item {
    /// What it matches.
    atom: Atom,
    /// The least times.
    min: u32,
    /// The most times, none for any number.
    max: Option<u32>,
}

/// What an item matches once.
#[derive(Debug, PartialEq)]
enum Atom {
    /// The character.
    Char(char),
    /// A character in one of the ranges.
    Class(Vec<(char, char)>),
    /// A white space character (`\s`).
    Space,
    /// A decimal digit (`\d`).
    Digit,
    /// One of the alternatives, each a sequence.
    Group(Vec<Vec<Item>>),
}

/// Why a pattern does not read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PatternError;

/// Whether the whole of `value` matches `pattern`.
///
/// # Errors
///
/// [`PatternError`] when the pattern uses a form that the matcher does not read.
pub(crate) fn matches(pattern: &str, value: &str) -> Result<bool, PatternError> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut parser = Parser {
        chars: &chars,
        at: 0,
    };
    let alternatives = parser.alternatives()?;
    if parser.at != chars.len() {
        return Err(PatternError);
    }
    let input: Vec<char> = value.chars().collect();
    let ends = group_ends(&alternatives, &input, &BTreeSet::from([0]));
    Ok(ends.contains(&input.len()))
}

/// A reader of a pattern's characters.
struct Parser<'p> {
    /// The pattern's characters.
    chars: &'p [char],
    /// The place of the next character.
    at: usize,
}

impl Parser<'_> {
    /// The next character, if any, without taking it.
    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    /// Takes the next character.
    fn take(&mut self) -> Result<char, PatternError> {
        let next = self.peek().ok_or(PatternError)?;
        self.at += 1;
        Ok(next)
    }

    /// The alternatives up to the end or to a `)`.
    fn alternatives(&mut self) -> Result<Vec<Vec<Item>>, PatternError> {
        let mut alternatives = vec![self.sequence()?];
        while self.peek() == Some('|') {
            self.at += 1;
            alternatives.push(self.sequence()?);
        }
        Ok(alternatives)
    }

    /// The items up to the end, a `|` or a `)`.
    fn sequence(&mut self) -> Result<Vec<Item>, PatternError> {
        let mut items = Vec::new();
        while let Some(next) = self.peek() {
            if next == '|' || next == ')' {
                break;
            }
            let atom = self.atom()?;
            let (min, max) = self.quantifier()?;
            items.push(Item { atom, min, max });
        }
        Ok(items)
    }

    /// One atom.
    fn atom(&mut self) -> Result<Atom, PatternError> {
        match self.take()? {
            '(' => {
                let alternatives = self.alternatives()?;
                if self.take()? != ')' {
                    return Err(PatternError);
                }
                Ok(Atom::Group(alternatives))
            }
            '[' => self.class(),
            '\\' => self.escape(),
            '.' | '^' | '$' | '*' | '+' | '?' | '{' | '}' | ']' => Err(PatternError),
            other => Ok(Atom::Char(other)),
        }
    }

    /// The escape after a `\`.
    fn escape(&mut self) -> Result<Atom, PatternError> {
        match self.take()? {
            's' => Ok(Atom::Space),
            'd' => Ok(Atom::Digit),
            next if "\\.-^?*+{}()[]|".contains(next) => Ok(Atom::Char(next)),
            _ => Err(PatternError),
        }
    }

    /// The character class after a `[`, without negation or subtraction.
    fn class(&mut self) -> Result<Atom, PatternError> {
        let mut ranges = Vec::new();
        loop {
            let first = match self.take()? {
                ']' if !ranges.is_empty() => return Ok(Atom::Class(ranges)),
                '\\' => self.class_escape()?,
                '[' | '^' => return Err(PatternError),
                other => other,
            };
            let last = if self.peek() == Some('-') && self.chars.get(self.at + 1) != Some(&']') {
                self.at += 1;
                match self.take()? {
                    '\\' => self.class_escape()?,
                    other => other,
                }
            } else {
                first
            };
            ranges.push((first, last));
        }
    }

    /// The character of an escape in a character class.
    fn class_escape(&mut self) -> Result<char, PatternError> {
        match self.take()? {
            next if "\\.-^[]".contains(next) => Ok(next),
            _ => Err(PatternError),
        }
    }

    /// The quantifier after an atom: once when none.
    fn quantifier(&mut self) -> Result<(u32, Option<u32>), PatternError> {
        let quantity = match self.peek() {
            Some('?') => (0, Some(1)),
            Some('*') => (0, None),
            Some('+') => (1, None),
            Some('{') => {
                self.at += 1;
                return self.counts();
            }
            _ => return Ok((1, Some(1))),
        };
        self.at += 1;
        Ok(quantity)
    }

    /// The counts of a quantifier after its `{`: `{n}`, `{n,}` or `{n,m}`.
    fn counts(&mut self) -> Result<(u32, Option<u32>), PatternError> {
        let min = self.number()?;
        let max = match self.take()? {
            '}' => return Ok((min, Some(min))),
            ',' if self.peek() == Some('}') => None,
            ',' => Some(self.number()?),
            _ => return Err(PatternError),
        };
        if self.take()? != '}' {
            return Err(PatternError);
        }
        Ok((min, max))
    }

    /// A decimal number.
    fn number(&mut self) -> Result<u32, PatternError> {
        let start = self.at;
        while self.peek().is_some_and(|next| next.is_ascii_digit()) {
            self.at += 1;
        }
        let digits: String = self
            .chars
            .get(start..self.at)
            .unwrap_or(&[])
            .iter()
            .collect();
        digits.parse().map_err(|_| PatternError)
    }
}

/// The places of `input` where a match of one of `alternatives` from one of `starts` ends.
fn group_ends(
    alternatives: &[Vec<Item>],
    input: &[char],
    starts: &BTreeSet<usize>,
) -> BTreeSet<usize> {
    let mut ends = BTreeSet::new();
    for sequence in alternatives {
        let mut places = starts.clone();
        for item in sequence {
            places = item_ends(item, input, &places);
        }
        ends.extend(places);
    }
    ends
}

/// The places where the item `item`, repeated within its counts, ends after one of `starts`.
fn item_ends(item: &Item, input: &[char], starts: &BTreeSet<usize>) -> BTreeSet<usize> {
    let mut ends = BTreeSet::new();
    let mut places = starts.clone();
    let mut seen = BTreeSet::new();
    let mut count = 0;
    loop {
        if count >= item.min {
            ends.extend(places.iter().copied());
        }
        if item.max.is_some_and(|max| count >= max) || places.is_empty() {
            return ends;
        }
        if item.max.is_none() && count >= item.min && places.is_subset(&seen) {
            return ends;
        }
        seen.extend(places.iter().copied());
        places = atom_ends(&item.atom, input, &places);
        count += 1;
    }
}

/// The places where one match of `atom` ends after one of `starts`.
fn atom_ends(atom: &Atom, input: &[char], starts: &BTreeSet<usize>) -> BTreeSet<usize> {
    if let Atom::Group(alternatives) = atom {
        return group_ends(alternatives, input, starts);
    }
    (starts.iter())
        .filter(|&&start| input.get(start).is_some_and(|&next| one(atom, next)))
        .map(|start| start + 1)
        .collect()
}

/// Whether the single-character atom `atom` matches `next`.
fn one(atom: &Atom, next: char) -> bool {
    match atom {
        Atom::Char(expected) => next == *expected,
        Atom::Class(ranges) => ranges
            .iter()
            .any(|&(low, high)| (low..=high).contains(&next)),
        Atom::Space => matches!(next, ' ' | '\t' | '\n' | '\r'),
        Atom::Digit => next.is_ascii_digit(),
        Atom::Group(_) => false,
    }
}

#[cfg(test)]
mod tests;
