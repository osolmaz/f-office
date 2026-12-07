//! Word `SEQ` sequence-number field parser and linear-pass evaluator.
//!
//! Tracks per-identifier counters in document order, supporting `\r N` (reset), `\c` (repeat
//! current), `\h` (hide unless `\#` is present), `\n` (next), `\s N` (reset on heading level
//! `<= N`), `\*` number formats (`Arabic`, `Roman`/`roman`, `ALPHABETIC`/`alphabetic`, `Ordinal`),
//! and `\#` numeric picture switches.

use std::collections::HashMap;

use super::decimal::FormulaDecimal;
use super::picture::format_numeric_picture;
use crate::configuration::NumberSeparators;
use crate::numbering::{Form, Format, format_number};
use crate::params::HEADING_LEVELS;

const LEVEL_COUNT: usize = HEADING_LEVELS as usize;

/// Number display format selected by a `\*` switch on a `SEQ` field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SeqFormat {
    /// Decimal Arabic numerals (`1, 2, 3`, default).
    #[default]
    Arabic,
    /// Uppercase Roman numerals (`I, II, III`).
    UpperRoman,
    /// Lowercase Roman numerals (`i, ii, iii`).
    LowerRoman,
    /// Uppercase letters (`A, B, C`).
    UpperAlphabetic,
    /// Lowercase letters (`a, b, c`).
    LowerAlphabetic,
    /// English ordinals (`1st, 2nd, 3rd`).
    Ordinal,
}

impl SeqFormat {
    fn format_value(self, value: i64) -> String {
        let fmt = match self {
            Self::Arabic => Format::Decimal,
            Self::UpperRoman => Format::UpperRoman,
            Self::LowerRoman => Format::LowerRoman,
            Self::UpperAlphabetic => Format::UpperLetter,
            Self::LowerAlphabetic => Format::LowerLetter,
            Self::Ordinal => Format::Signs(Form::Ordinal),
        };
        format_number(value, fmt)
    }
}

/// Parsed structure of a Word `SEQ` field instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParsedSeqField {
    /// Sequence identifier (normalized uppercase for case-insensitive lookup).
    pub identifier: String,
    /// Optional `\r N` reset value.
    pub reset: Option<i64>,
    /// Whether `\c` repeats the current counter without incrementing.
    pub repeat_current: bool,
    /// Whether `\h` hides output (overridden when `picture` is `Some`).
    pub hidden: bool,
    /// Optional `\s N` heading level (`1..=9`) that resets this sequence.
    pub reset_heading_level: Option<u8>,
    /// Number display format from `\*`.
    pub format: SeqFormat,
    /// Optional `\#` numeric picture switch.
    pub picture: Option<String>,
}

/// Parses a Word `SEQ <Identifier> [switches...]` instruction string.
///
/// Returns `None` when `instruction` is not a `SEQ` field or has no identifier.
#[must_use]
pub fn parse_seq_field(instruction: &str) -> Option<ParsedSeqField> {
    let trimmed = instruction.trim();
    let (head, rest) = split_first_word(trimmed)?;
    if !head.eq_ignore_ascii_case("SEQ") {
        return None;
    }
    let (id_token, mut tail) = next_arg(rest.trim_start())?;
    if id_token.is_empty() || id_token.starts_with('\\') {
        return None;
    }
    let mut parsed = ParsedSeqField {
        identifier: id_token.to_ascii_uppercase(),
        reset: None,
        repeat_current: false,
        hidden: false,
        reset_heading_level: None,
        format: SeqFormat::Arabic,
        picture: None,
    };

    // Optional bookmark argument before the first switch.
    let trimmed_tail = tail.trim_start();
    if !trimmed_tail.is_empty()
        && !trimmed_tail.starts_with('\\')
        && let Some((_, after_bm)) = next_arg(trimmed_tail)
    {
        tail = after_bm;
    }

    parse_seq_switches(tail, &mut parsed);
    Some(parsed)
}

fn parse_seq_switches(mut tail: &str, out: &mut ParsedSeqField) {
    while let Some(pos) = tail.find('\\') {
        let Some(after_bs) = tail.get(pos + 1..) else {
            break;
        };
        let mut chars = after_bs.chars();
        let Some(flag) = chars.next() else {
            break;
        };
        let after_flag = chars.as_str();
        tail = apply_seq_switch(flag, after_flag, out);
    }
}

fn apply_seq_switch<'a>(flag: char, after_flag: &'a str, out: &mut ParsedSeqField) -> &'a str {
    match flag.to_ascii_lowercase() {
        'c' => {
            out.repeat_current = true;
            after_flag
        }
        'h' => {
            out.hidden = true;
            after_flag
        }
        'n' => {
            out.repeat_current = false;
            after_flag
        }
        'r' => {
            let trimmed = after_flag.trim_start();
            if let Some((arg, rest)) = next_arg(trimmed)
                && let Ok(val) = arg.parse::<i64>()
            {
                out.reset = Some(val);
                return rest;
            }
            out.reset = Some(0);
            after_flag
        }
        's' => {
            let trimmed = after_flag.trim_start();
            if let Some((arg, rest)) = next_arg(trimmed)
                && let Ok(lvl) = arg.parse::<u8>()
            {
                if (1..=HEADING_LEVELS).contains(&lvl) {
                    out.reset_heading_level = Some(lvl);
                }
                return rest;
            }
            after_flag
        }
        '*' => {
            let trimmed = after_flag.trim_start();
            if let Some((arg, rest)) = next_arg(trimmed) {
                apply_format_switch(&arg, out);
                return rest;
            }
            after_flag
        }
        '#' => {
            let trimmed = after_flag.trim_start();
            if let Some((arg, rest)) = next_arg(trimmed) {
                out.picture = Some(arg);
                return rest;
            }
            after_flag
        }
        _ => after_flag,
    }
}

fn apply_format_switch(arg: &str, out: &mut ParsedSeqField) {
    if arg.eq_ignore_ascii_case("ARABIC") {
        out.format = SeqFormat::Arabic;
    } else if arg.eq_ignore_ascii_case("ORDINAL") {
        out.format = SeqFormat::Ordinal;
    } else if arg.eq_ignore_ascii_case("ROMAN") {
        out.format = if arg.starts_with(|c: char| c.is_ascii_uppercase()) {
            SeqFormat::UpperRoman
        } else {
            SeqFormat::LowerRoman
        };
    } else if arg.eq_ignore_ascii_case("ALPHABETIC") {
        out.format = if arg.starts_with(|c: char| c.is_ascii_uppercase()) {
            SeqFormat::UpperAlphabetic
        } else {
            SeqFormat::LowerAlphabetic
        };
    }
}

pub(super) fn split_first_word(s: &str) -> Option<(&str, &str)> {
    let trimmed = s.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    match trimmed.find(char::is_whitespace) {
        Some(idx) => Some((trimmed.get(..idx)?, trimmed.get(idx..)?)),
        None => Some((trimmed, "")),
    }
}

pub(super) fn next_arg(s: &str) -> Option<(String, &str)> {
    let trimmed = s.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(after_open) = trimmed.strip_prefix('"') {
        let mut out = String::new();
        let mut escaped = false;
        for (idx, ch) in after_open.char_indices() {
            if escaped {
                out.push(ch);
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                let rest = after_open.get(idx + 1..).unwrap_or_default();
                return Some((out, rest));
            } else {
                out.push(ch);
            }
        }
        return Some((out, ""));
    }
    let end = trimmed
        .find(|c: char| c.is_whitespace() || c == '\\')
        .unwrap_or(trimmed.len());
    let token = trimmed.get(..end)?;
    let rest = trimmed.get(end..).unwrap_or_default();
    Some((token.to_owned(), rest))
}

#[derive(Clone, Debug, Default)]
struct SeqState {
    value: i64,
    seen_heading_epochs: [u64; LEVEL_COUNT],
}

/// Linear-pass tracker for Word `SEQ` counters across a document body.
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SeqTracker {
    counters: HashMap<String, SeqState>,
    heading_epochs: [u64; LEVEL_COUNT],
}

impl SeqTracker {
    /// Creates a new tracker with all sequence counters at zero.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a heading paragraph of 1-based outline level `level` (`1..=9`), invalidating
    /// `\s N` sequences for `N >= level`.
    pub fn on_heading(&mut self, level: u8) {
        let Some(idx) = usize::from(level).checked_sub(1) else {
            return;
        };
        if let Some(slice) = self.heading_epochs.get_mut(idx..) {
            for epoch in slice {
                *epoch = epoch.saturating_add(1);
            }
        }
    }

    /// Returns the current value of sequence `identifier` (or `0` if unseen).
    #[must_use]
    pub fn current(&self, identifier: &str) -> i64 {
        self.counters
            .get(&identifier.to_ascii_uppercase())
            .map_or(0, |s| s.value)
    }

    /// Evaluates one `SEQ` field instruction in the main body, updating the sequence counter and
    /// returning the formatted display string (or `None` if `instruction` is not a `SEQ` field).
    #[must_use]
    pub fn evaluate(&mut self, instruction: &str, separators: NumberSeparators) -> Option<String> {
        let parsed = parse_seq_field(instruction)?;
        let state = self
            .counters
            .entry(parsed.identifier.clone())
            .or_insert_with(|| SeqState {
                value: 0,
                seen_heading_epochs: self.heading_epochs,
            });

        if let Some(level) = parsed.reset_heading_level
            && let Some(idx) = usize::from(level).checked_sub(1)
            && state.seen_heading_epochs.get(idx) != self.heading_epochs.get(idx)
        {
            state.value = 0;
        }
        state.seen_heading_epochs = self.heading_epochs;

        if let Some(reset_val) = parsed.reset {
            state.value = reset_val;
        } else if !parsed.repeat_current {
            state.value = state.value.saturating_add(1);
        }

        let value = state.value;
        Some(format_seq_output(value, &parsed, separators))
    }

    /// Evaluates a read-only `SEQ ... \c` field in a header or footer without mutating counters.
    /// Returns `None` if `instruction` is not a `SEQ` field or does not carry `\c`.
    #[must_use]
    pub fn evaluate_readonly(
        &self,
        instruction: &str,
        separators: NumberSeparators,
    ) -> Option<String> {
        let parsed = parse_seq_field(instruction)?;
        if !parsed.repeat_current {
            return None;
        }
        let value = self.current(&parsed.identifier);
        Some(format_seq_output(value, &parsed, separators))
    }
}

fn format_seq_output(value: i64, parsed: &ParsedSeqField, separators: NumberSeparators) -> String {
    if let Some(pic) = parsed.picture.as_deref() {
        // Word overrides `\h` when a `\#` picture switch is present.
        return format_numeric_picture(FormulaDecimal::from_i64(value), pic, separators)
            .unwrap_or_else(|_| value.to_string());
    }
    if parsed.hidden {
        return String::new();
    }
    parsed.format.format_value(value)
}
