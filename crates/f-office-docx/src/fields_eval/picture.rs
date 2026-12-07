//! Word numeric picture switch (`\#`) and default number formatting.
//!
//! Rules:
//! - Default precision (no `\#`): `max(2, max_literal_decimals)` decimal places, rounded half
//!   away from zero, with trailing fractional zeros trimmed.
//! - Picture switches (`\#`): up to 3 semicolon-separated sign sections (`pos;neg;zero`),
//!   `0`/`#`/`x` digit placeholders, grouping via `NumberSeparators::group()`, decimal point via
//!   `NumberSeparators::decimal()`, single-quoted literals `'...'`, and literal `%` (not ×100).

use std::fmt::Write as _;

use f_office_units::scale::THOUSANDTHS_DIGITS;

use super::decimal::{ArithmeticError, FormulaDecimal};
use crate::configuration::NumberSeparators;
use crate::params::FORMULA_DECIMAL_PLACES;

/// Formats `value` using Word's default precision when no `\#` picture switch is present.
pub(crate) fn format_default(
    value: FormulaDecimal,
    max_literal_decimals: u32,
    separators: NumberSeparators,
) -> Result<String, ArithmeticError> {
    let places = max_literal_decimals.clamp(2, FORMULA_DECIMAL_PLACES);
    let (neg, whole, frac) = value.split_rounded(places)?;
    let mut out = String::new();
    if neg && (whole > 0 || frac > 0) {
        out.push('-');
    }
    let _ = write!(out, "{whole}");
    if frac > 0 {
        let padded = format!("{frac:0>width$}", width = places as usize);
        let trimmed = padded.trim_end_matches('0');
        if !trimmed.is_empty() {
            out.push(separators.decimal());
            out.push_str(trimmed);
        }
    }
    Ok(out)
}

/// Formats `value` using a Word numeric picture switch (`\#`) string.
///
/// # Errors
///
/// Returns an error message when rounding `value` overflows the fixed-point range.
pub fn format_numeric_picture(
    value: FormulaDecimal,
    picture: &str,
    separators: NumberSeparators,
) -> Result<String, &'static str> {
    format_picture_inner(value, picture, separators).map_err(|_| "!Number Overflow")
}

pub(crate) fn format_picture_inner(
    value: FormulaDecimal,
    picture: &str,
    separators: NumberSeparators,
) -> Result<String, ArithmeticError> {
    let stripped = strip_outer_quotes(picture.trim());
    if stripped.is_empty() {
        return format_default(value, 0, separators);
    }
    let sections = split_sections(stripped);
    let (section, force_negative_sign, use_magnitude) = select_section(&sections, value);
    let target = if use_magnitude {
        value.checked_abs()?
    } else {
        value
    };
    render_section(section, target, value, force_negative_sign, separators)
}

fn strip_outer_quotes(s: &str) -> &str {
    s.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(s)
}

fn split_sections(picture: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_single_quote = false;
    let mut escaped = false;
    for (idx, ch) in picture.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && !in_single_quote {
            escaped = true;
            continue;
        }
        if ch == '\'' {
            in_single_quote = !in_single_quote;
            continue;
        }
        if ch == ';' && !in_single_quote {
            if let Some(slice) = picture.get(start..idx) {
                out.push(slice);
            }
            start = idx + ch.len_utf8();
        }
    }
    if let Some(tail) = picture.get(start..) {
        out.push(tail);
    }
    out
}

fn select_section<'a>(sections: &[&'a str], value: FormulaDecimal) -> (&'a str, bool, bool) {
    let first = sections.first().copied().unwrap_or_default();
    match sections.len() {
        0 | 1 => (first, value.is_negative(), true),
        2 => {
            if value.is_negative() {
                (sections.get(1).copied().unwrap_or(first), false, true)
            } else {
                (first, false, false)
            }
        }
        _ => {
            if value.is_zero() {
                (sections.get(2).copied().unwrap_or(first), false, true)
            } else if value.is_negative() {
                (sections.get(1).copied().unwrap_or(first), false, true)
            } else {
                (first, false, false)
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Token {
    Literal(char),
    Zero,
    Optional,
    Trunc,
    Decimal,
    Group,
    SignPlus,
    SignMinus,
}

fn tokenize_section(section: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = section.chars();
    let mut in_single_quote = false;
    while let Some(ch) = chars.next() {
        if in_single_quote {
            if ch == '\'' {
                in_single_quote = false;
            } else {
                tokens.push(Token::Literal(ch));
            }
            continue;
        }
        match ch {
            '\'' => in_single_quote = true,
            '\\' => {
                if let Some(next) = chars.next() {
                    tokens.push(Token::Literal(next));
                }
            }
            '0' => tokens.push(Token::Zero),
            '#' => tokens.push(Token::Optional),
            'x' | 'X' => tokens.push(Token::Trunc),
            '.' => tokens.push(Token::Decimal),
            ',' => tokens.push(Token::Group),
            '+' => tokens.push(Token::SignPlus),
            '-' => tokens.push(Token::SignMinus),
            other => tokens.push(Token::Literal(other)),
        }
    }
    tokens
}

struct SectionMetrics {
    digit_span: Option<(usize, usize)>,
    int_zeros: usize,
    int_slots: usize,
    int_trunc: bool,
    grouped: bool,
    frac_zeros: usize,
    frac_slots: usize,
    has_explicit_sign: bool,
}

impl SectionMetrics {
    fn extend_span(&mut self, idx: usize) {
        self.digit_span = Some(match self.digit_span {
            Some((first, _)) => (first, idx),
            None => (idx, idx),
        });
    }

    fn record_digit(&mut self, idx: usize, tok: Token, seen_decimal: bool) {
        self.extend_span(idx);
        if seen_decimal {
            self.frac_slots += 1;
            if tok == Token::Zero {
                self.frac_zeros += 1;
            }
        } else {
            self.int_slots += 1;
            if tok == Token::Zero {
                self.int_zeros += 1;
            }
            if tok == Token::Trunc {
                self.int_trunc = true;
            }
        }
    }
}

fn analyze_tokens(tokens: &[Token]) -> SectionMetrics {
    let mut seen_decimal = false;
    let mut metrics = SectionMetrics {
        digit_span: None,
        int_zeros: 0,
        int_slots: 0,
        int_trunc: false,
        grouped: false,
        frac_zeros: 0,
        frac_slots: 0,
        has_explicit_sign: false,
    };

    for (idx, tok) in tokens.iter().copied().enumerate() {
        match tok {
            Token::Zero | Token::Optional | Token::Trunc => {
                metrics.record_digit(idx, tok, seen_decimal);
            }
            Token::Decimal if !seen_decimal => {
                seen_decimal = true;
                metrics.extend_span(idx);
            }
            Token::Group if !seen_decimal => {
                metrics.grouped = true;
                if metrics.digit_span.is_some() {
                    metrics.extend_span(idx);
                }
            }
            Token::SignPlus | Token::SignMinus => {
                metrics.has_explicit_sign = true;
            }
            Token::Literal(_) | Token::Decimal | Token::Group => {}
        }
    }
    metrics
}

fn render_section(
    section: &str,
    magnitude: FormulaDecimal,
    original: FormulaDecimal,
    force_negative_sign: bool,
    separators: NumberSeparators,
) -> Result<String, ArithmeticError> {
    let tokens = tokenize_section(section);
    let m = analyze_tokens(&tokens);

    let Some((first_num_idx, last_num_idx)) = m.digit_span else {
        let mut out = String::new();
        emit_slice(&tokens, original, separators, &mut out);
        return Ok(out);
    };

    let frac_places = u32::try_from(m.frac_slots)
        .unwrap_or(FORMULA_DECIMAL_PLACES)
        .min(FORMULA_DECIMAL_PLACES);
    let (_, whole, frac) = magnitude.split_rounded(frac_places)?;
    let is_effectively_zero = whole == 0 && frac == 0;

    let int_str = format_integer_part(whole, &m, separators);
    let frac_str = format_fraction_part(frac, frac_places as usize, m.frac_zeros);

    let mut out = String::new();
    if force_negative_sign && !m.has_explicit_sign && !is_effectively_zero {
        out.push('-');
    }
    if let Some(prefix) = tokens.get(..first_num_idx) {
        emit_slice(prefix, original, separators, &mut out);
    }
    out.push_str(&int_str);
    if !frac_str.is_empty() {
        out.push(separators.decimal());
        out.push_str(&frac_str);
    }
    if let Some(suffix) = tokens.get(last_num_idx + 1..) {
        emit_slice(suffix, original, separators, &mut out);
    }
    Ok(out)
}

fn emit_slice(
    tokens: &[Token],
    original: FormulaDecimal,
    separators: NumberSeparators,
    out: &mut String,
) {
    for tok in tokens.iter().copied() {
        match tok {
            Token::Literal(c) => out.push(c),
            Token::Decimal => out.push(separators.decimal()),
            Token::Group => out.push(separators.group()),
            Token::SignPlus => out.push(sign_plus_char(original)),
            Token::SignMinus => out.push(sign_minus_char(original)),
            Token::Zero | Token::Optional | Token::Trunc => {}
        }
    }
}

fn sign_plus_char(v: FormulaDecimal) -> char {
    if v.is_negative() {
        '-'
    } else if v.is_zero() {
        ' '
    } else {
        '+'
    }
}

fn sign_minus_char(v: FormulaDecimal) -> char {
    if v.is_negative() { '-' } else { ' ' }
}

fn format_integer_part(whole: u128, m: &SectionMetrics, separators: NumberSeparators) -> String {
    let mut digits = if whole == 0 && m.int_zeros == 0 {
        String::new()
    } else {
        format!("{whole}")
    };
    if digits.len() < m.int_zeros {
        digits = format!("{digits:0>width$}", width = m.int_zeros);
    }
    if m.int_trunc && digits.len() > m.int_slots {
        let start = digits.len() - m.int_slots;
        digits = digits.get(start..).unwrap_or(&digits).to_owned();
    }
    if !m.grouped || digits.len() <= THOUSANDTHS_DIGITS {
        return digits;
    }
    let mut grouped = String::with_capacity(digits.len() + digits.len() / THOUSANDTHS_DIGITS);
    let len = digits.len();
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx).is_multiple_of(THOUSANDTHS_DIGITS) {
            grouped.push(separators.group());
        }
        grouped.push(ch);
    }
    grouped
}

fn format_fraction_part(frac: u128, frac_slots: usize, frac_zeros: usize) -> String {
    if frac_slots == 0 {
        return String::new();
    }
    let padded = format!("{frac:0>frac_slots$}");
    let bytes = padded.as_bytes();
    let mut keep = bytes.len();
    while keep > frac_zeros && bytes.get(keep - 1) == Some(&b'0') {
        keep -= 1;
    }
    padded.get(..keep).unwrap_or_default().to_owned()
}
