//! Word `TOC` (Table of Contents) and `TOC \c` / `TOC \a` (Table of Figures) instruction
//! representation and entry paragraph synthesizer.
//!
//! Switch parsing delegates to [`crate::body::toc::parse_instruction`] so layout outline reading
//! and edit-time TOC/TOF rebuild always agree on every switch.

use std::fmt::Write as _;

use crate::body::toc::{Switches, parse_instruction};
use crate::params::HEADING_LEVELS;

/// Target items collected by a `TOC` field.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TocKind {
    /// Headings with 1-based outline levels in `min_level..=max_level` (`\o` / `\u` / default),
    /// optionally combined with `\t` styles or `\f`/`\l` `TC` fields.
    Headings {
        /// Lowest included 1-based heading level (`1..=9`).
        min_level: u8,
        /// Highest included 1-based heading level (`1..=9`).
        max_level: u8,
    },
    /// Entries selected only by custom style mappings (`\t`) and/or `TC` fields (`\f`, `\l`),
    /// without outline levels.
    Custom,
    /// Captions containing a `SEQ <identifier>` field (`\c "Figure"` or `\a "Figure"`).
    Sequence {
        /// Sequence identifier (normalized uppercase).
        identifier: String,
        /// Whether `\a` omits the caption label and sequence number.
        omit_label: bool,
    },
}

/// Parsed configuration of a Word `TOC` field instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParsedTocField {
    /// Whether this table lists headings, custom style/`TC` entries, or `SEQ` captions.
    pub kind: TocKind,
    /// Whether `\h` wraps each entry in an internal hyperlink.
    pub hyperlinks: bool,
    /// Optional 1-based inclusive range of levels whose page numbers are omitted (`\n`).
    pub omit_page_numbers: Option<(u8, u8)>,
    /// Optional custom separator between entry title and page number (`\p`).
    pub separator: Option<String>,
    /// Selection switches shared with the layout's TOC reader (`\o`, `\u`, `\t`, `\f`, `\l`).
    pub(crate) switches: Switches,
}

impl ParsedTocField {
    /// Returns `true` when page numbers should be omitted for 1-based `level`.
    #[must_use]
    pub const fn omits_page_number(&self, level: u8) -> bool {
        match self.omit_page_numbers {
            Some((lo, hi)) => level >= lo && level <= hi,
            None => false,
        }
    }
}

/// One resolved TOC/TOF entry ready to be serialized into WordprocessingML.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TocEntrySpec {
    /// 1-based entry level (`1..=9` for headings, `1` for captions).
    pub level: u8,
    /// Display title text of the heading or caption.
    pub text: String,
    /// Internal bookmark anchor on the target paragraph (e.g. `_Toc1000001`).
    pub bookmark: String,
    /// Resolved page number display string (e.g. `"2"` or `"iv"`).
    pub page_text: String,
}

/// Parses a Word `TOC ...` field instruction string using the library's TOC switch parser.
///
/// Returns `None` when `instruction` does not begin with `TOC`.
#[must_use]
pub fn parse_toc_field(instruction: &str) -> Option<ParsedTocField> {
    let parsed = parse_instruction(instruction)?;
    let kind = if parsed.is_figures {
        match parsed.sequence {
            Some(seq) => TocKind::Sequence {
                identifier: seq.identifier,
                omit_label: seq.omit_label,
            },
            None => TocKind::Custom,
        }
    } else if let Some(range) = &parsed.switches.outline_levels {
        TocKind::Headings {
            min_level: *range.start() + 1,
            max_level: *range.end() + 1,
        }
    } else {
        TocKind::Custom
    };
    let omit_page_numbers = parsed
        .omit_page_numbers
        .map(|range| (*range.start() + 1, *range.end() + 1));
    Some(ParsedTocField {
        kind,
        hyperlinks: parsed.hyperlinks,
        omit_page_numbers,
        separator: parsed.separator,
        switches: parsed.switches,
    })
}

/// Renders the complete multi-paragraph WordprocessingML XML for a rebuilt `TOC` / `TOF` field.
#[must_use]
pub(crate) fn render_toc_xml(
    w_prefix: &str,
    original_instr: &str,
    spec: &ParsedTocField,
    entries: &[TocEntrySpec],
    tab_pos_twips: i64,
    escape_xml: impl Fn(&str) -> String,
) -> String {
    let p = w_prefix;
    let code = escape_xml(original_instr.trim());
    let open_field = format!(
        "<{p}r><{p}fldChar {p}fldCharType=\"begin\"/></{p}r>\
         <{p}r><{p}instrText xml:space=\"preserve\"> {code} </{p}instrText></{p}r>\
         <{p}r><{p}fldChar {p}fldCharType=\"separate\"/></{p}r>"
    );
    let close_field = format!("<{p}r><{p}fldChar {p}fldCharType=\"end\"/></{p}r>");

    if entries.is_empty() {
        return format!(
            "<{p}p>{open_field}<{p}r><{p}t>No table of contents entries found.</{p}t></{p}r>{close_field}</{p}p>"
        );
    }

    let mut out = String::new();
    for (idx, entry) in entries.iter().enumerate() {
        let ppr = build_entry_ppr(p, spec, entry.level, tab_pos_twips);
        let inline = build_entry_inline(p, spec, entry, &escape_xml);
        if idx == 0 {
            let _ = write!(out, "<{p}p>{ppr}{open_field}{inline}</{p}p>");
        } else {
            let _ = write!(out, "<{p}p>{ppr}{inline}</{p}p>");
        }
    }
    let _ = write!(out, "<{p}p>{close_field}</{p}p>");
    out
}

fn build_entry_ppr(p: &str, spec: &ParsedTocField, level: u8, tab_pos_twips: i64) -> String {
    let style = match spec.kind {
        TocKind::Headings { .. } | TocKind::Custom => {
            format!("TOC{}", level.clamp(1, HEADING_LEVELS))
        }
        TocKind::Sequence { .. } => "TableofFigures".to_owned(),
    };
    let tabs = if !spec.omits_page_number(level) && spec.separator.is_none() {
        format!(
            "<{p}tabs><{p}tab {p}val=\"right\" {p}leader=\"dot\" {p}pos=\"{tab_pos_twips}\"/></{p}tabs>"
        )
    } else {
        String::new()
    };
    format!("<{p}pPr><{p}pStyle {p}val=\"{style}\"/>{tabs}</{p}pPr>")
}

fn build_entry_inline(
    p: &str,
    spec: &ParsedTocField,
    entry: &TocEntrySpec,
    escape_xml: &impl Fn(&str) -> String,
) -> String {
    let title = escape_xml(&entry.text);
    let mut inner = format!("<{p}r><{p}t xml:space=\"preserve\">{title}</{p}t></{p}r>");

    if !spec.omits_page_number(entry.level) {
        match spec.separator.as_deref() {
            Some(sep) => {
                let esc_sep = escape_xml(sep);
                let _ = write!(
                    inner,
                    "<{p}r><{p}t xml:space=\"preserve\">{esc_sep}</{p}t></{p}r>"
                );
            }
            None => {
                let _ = write!(inner, "<{p}r><{p}tab/></{p}r>");
            }
        }
        let bm = escape_xml(&entry.bookmark);
        let page = escape_xml(&entry.page_text);
        let _ = write!(
            inner,
            "<{p}r><{p}fldChar {p}fldCharType=\"begin\"/></{p}r>\
             <{p}r><{p}instrText xml:space=\"preserve\"> PAGEREF {bm} \\h </{p}instrText></{p}r>\
             <{p}r><{p}fldChar {p}fldCharType=\"separate\"/></{p}r>\
             <{p}r><{p}t>{page}</{p}t></{p}r>\
             <{p}r><{p}fldChar {p}fldCharType=\"end\"/></{p}r>"
        );
    }

    if spec.hyperlinks {
        let bm = escape_xml(&entry.bookmark);
        format!("<{p}hyperlink {p}anchor=\"{bm}\" {p}history=\"1\">{inner}</{p}hyperlink>")
    } else {
        inner
    }
}
