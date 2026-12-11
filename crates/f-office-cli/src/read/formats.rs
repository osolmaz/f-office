//! The formatting of the blocks in the reply of `read`, kept short: a paragraph's formatting
//! where it differs from the document's defaults, the font of its text where it differs from
//! them, and each run's font where it differs from its paragraph's.

use f_office::{
    BorderLine, BorderSide, CellFormat, FieldKind, FontLook, HighlightColor, Indent, Length,
    LineSpacing, ListItem, Merge, ParagraphLook, Spacing, Strike, TextSpan, Underline,
    VerticalAlign,
};
use serde::Serialize;

/// The paragraph formatting of a block where it differs from the defaults, or all of it for
/// the defaults, as Word's Paragraph dialog shows it. Each length is in points.
#[derive(Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct ParagraphReply {
    /// The side or the way that the lines align on the page: left, centered, right,
    /// justified, distributed or thai distributed. The start of a right-to-left paragraph is
    /// its right side.
    #[serde(skip_serializing_if = "Option::is_none")]
    alignment: Option<&'static str>,
    /// Whether the paragraph runs from right to left.
    #[serde(skip_serializing_if = "Option::is_none")]
    right_to_left: Option<bool>,
    /// The left indent: the start of the first line where the paragraph has a hanging indent,
    /// as Word reports it.
    #[serde(skip_serializing_if = "Option::is_none")]
    left_pt: Option<f64>,
    /// The left indent in characters, whose length depends on the size of the text.
    #[serde(skip_serializing_if = "Option::is_none")]
    left_chars: Option<f64>,
    /// The right indent.
    #[serde(skip_serializing_if = "Option::is_none")]
    right_pt: Option<f64>,
    /// The right indent in characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    right_chars: Option<f64>,
    /// The indent of the first line from the left indent.
    #[serde(skip_serializing_if = "Option::is_none")]
    first_line_pt: Option<f64>,
    /// The indent of the first line in characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    first_line_chars: Option<f64>,
    /// The hanging indent: how far the first line starts left of the other lines.
    #[serde(skip_serializing_if = "Option::is_none")]
    hanging_pt: Option<f64>,
    /// The hanging indent in characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    hanging_chars: Option<f64>,
    /// The space above the paragraph.
    #[serde(skip_serializing_if = "Option::is_none")]
    before_pt: Option<f64>,
    /// The space above the paragraph in lines.
    #[serde(skip_serializing_if = "Option::is_none")]
    before_lines: Option<f64>,
    /// The space above the paragraph is Word's choice, as for HTML (Auto).
    #[serde(skip_serializing_if = "Option::is_none")]
    before_auto: Option<bool>,
    /// The space below the paragraph.
    #[serde(skip_serializing_if = "Option::is_none")]
    after_pt: Option<f64>,
    /// The space below the paragraph in lines.
    #[serde(skip_serializing_if = "Option::is_none")]
    after_lines: Option<f64>,
    /// The space below the paragraph is Word's choice, as for HTML (Auto).
    #[serde(skip_serializing_if = "Option::is_none")]
    after_auto: Option<bool>,
    /// The line spacing as a multiple of single lines, such as 1, 1.15 or 2.
    #[serde(skip_serializing_if = "Option::is_none")]
    line_multiple: Option<f64>,
    /// The line spacing of exactly this height.
    #[serde(skip_serializing_if = "Option::is_none")]
    line_exactly_pt: Option<f64>,
    /// The line spacing of at least this height.
    #[serde(skip_serializing_if = "Option::is_none")]
    line_at_least_pt: Option<f64>,
    /// Page break before.
    #[serde(skip_serializing_if = "Option::is_none")]
    page_break_before: Option<bool>,
    /// Keep with next.
    #[serde(skip_serializing_if = "Option::is_none")]
    keep_with_next: Option<bool>,
    /// Keep lines together.
    #[serde(skip_serializing_if = "Option::is_none")]
    keep_lines_together: Option<bool>,
    /// Widow/orphan control.
    #[serde(skip_serializing_if = "Option::is_none")]
    widow_control: Option<bool>,
    /// Don't add space between paragraphs of the same style.
    #[serde(skip_serializing_if = "Option::is_none")]
    contextual_spacing: Option<bool>,
    /// The fill behind the paragraph, as RRGGBB, or none.
    #[serde(skip_serializing_if = "Option::is_none")]
    shading: Option<String>,
    /// The paragraph's borders, all its sides where they differ.
    #[serde(skip_serializing_if = "is_default")]
    borders: Sides,
}

impl ParagraphReply {
    /// The formatting of `look` where it differs from `base`, or all of it without a base.
    pub(crate) fn of(look: &ParagraphLook, base: Option<&ParagraphLook>) -> Self {
        let pick = |field: fn(&ParagraphLook) -> bool| changed(field(look), base.map(field));
        let (left_pt, left_chars) = indent(changed(look.left, base.map(|base| base.left)));
        let (right_pt, right_chars) = indent(changed(look.right, base.map(|base| base.right)));
        let first = changed(look.first_line, base.map(|base| base.first_line));
        let (first_line, hanging) = first_line(first);
        let (before_pt, before_lines, before_auto) =
            spacing(changed(look.before, base.map(|base| base.before)));
        let (after_pt, after_lines, after_auto) =
            spacing(changed(look.after, base.map(|base| base.after)));
        let (line_multiple, line_exactly_pt, line_at_least_pt) =
            line(changed(look.line, base.map(|base| base.line)));
        let shading = changed(look.shading, base.map(|base| base.shading));
        let borders = changed(&look.borders, base.map(|base| &base.borders));
        Self {
            alignment: changed(
                look.alignment_name(),
                base.map(ParagraphLook::alignment_name),
            ),
            right_to_left: pick(|look| look.right_to_left),
            left_pt,
            left_chars,
            right_pt,
            right_chars,
            first_line_pt: first_line.0,
            first_line_chars: first_line.1,
            hanging_pt: hanging.0,
            hanging_chars: hanging.1,
            before_pt,
            before_lines,
            before_auto,
            after_pt,
            after_lines,
            after_auto,
            line_multiple,
            line_exactly_pt,
            line_at_least_pt,
            page_break_before: pick(|look| look.page_break_before),
            keep_with_next: pick(|look| look.keep_with_next),
            keep_lines_together: pick(|look| look.keep_lines_together),
            widow_control: pick(|look| look.widow_control),
            contextual_spacing: pick(|look| look.contextual_spacing),
            shading: shading.map(fill),
            borders: borders.map_or_else(Sides::default, |borders| Sides::of(borders)),
        }
    }
}

/// The font of some text where it differs from a base, or all of it without a base, as Word's
/// Font dialog shows it.
#[derive(Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct FontReply {
    /// The font that the properties name for Latin text; the face that draws it depends on the
    /// fonts of the host.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    /// The size in points.
    #[serde(skip_serializing_if = "Option::is_none")]
    size_pt: Option<f64>,
    /// Bold.
    #[serde(skip_serializing_if = "Option::is_none")]
    bold: Option<bool>,
    /// Italic.
    #[serde(skip_serializing_if = "Option::is_none")]
    italic: Option<bool>,
    /// The underline: none, single, words, double, thick, dotted, dash, wave and the other
    /// names of `ST_Underline`.
    #[serde(skip_serializing_if = "Option::is_none")]
    underline: Option<&'static str>,
    /// The line through the text: none, single or double.
    #[serde(skip_serializing_if = "Option::is_none")]
    strike: Option<&'static str>,
    /// The color as RRGGBB, or auto.
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<String>,
    /// The highlight, such as yellow, or none.
    #[serde(skip_serializing_if = "Option::is_none")]
    highlight: Option<&'static str>,
    /// The place of the text: baseline, superscript or subscript.
    #[serde(skip_serializing_if = "Option::is_none")]
    vertical: Option<&'static str>,
    /// All caps.
    #[serde(skip_serializing_if = "Option::is_none")]
    caps: Option<bool>,
    /// Small caps.
    #[serde(skip_serializing_if = "Option::is_none")]
    small_caps: Option<bool>,
    /// Hidden.
    #[serde(skip_serializing_if = "Option::is_none")]
    hidden: Option<bool>,
}

impl FontReply {
    /// The font `font` where it differs from `base`, or all of it without a base.
    pub(crate) fn of(font: &FontLook, base: Option<&FontLook>) -> Self {
        let pick = |field: fn(&FontLook) -> bool| changed(field(font), base.map(field));
        let name = changed(&font.name, base.map(|base| &base.name)).and_then(Clone::clone);
        let color = changed(font.color, base.map(|base| base.color));
        let highlight = changed(font.highlight, base.map(|base| base.highlight));
        Self {
            name,
            size_pt: changed(font.size, base.map(|base| base.size)).map(Length::points_f64),
            bold: pick(|font| font.bold),
            italic: pick(|font| font.italic),
            underline: changed(font.underline, base.map(|base| base.underline))
                .map(Underline::name),
            strike: changed(font.strike, base.map(|base| base.strike)).map(Strike::name),
            color: color.map(|color| color.map_or_else(|| "auto".to_owned(), hex)),
            highlight: highlight.map(|highlight| highlight.map_or("none", HighlightColor::name)),
            vertical: changed(font.vertical, base.map(|base| base.vertical))
                .map(VerticalAlign::name),
            caps: pick(|font| font.caps),
            small_caps: pick(|font| font.small_caps),
            hidden: pick(|font| font.hidden),
        }
    }
}

/// A run of a paragraph's text in one font: the text, the properties of its font that differ
/// from its paragraph's font, and the field whose value it shows.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct RunReply {
    /// The text, as the paragraph's text gives it.
    text: String,
    /// The field whose value the text shows, such as PAGE or NUMPAGES, whose text is a marker
    /// such as {PAGE}: the layout gives the value.
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'static str>,
    /// The properties of the run's font that differ from the paragraph's font.
    #[serde(flatten)]
    font: FontReply,
}

/// The font of a paragraph's text whose spans are `spans`: their one font when all of them
/// have the same, as Word's Font dialog shows it for the whole paragraph, or else `styled`, the
/// font that the paragraph's styles give its text.
pub(crate) fn text_font<'f>(spans: &'f [TextSpan], styled: &'f FontLook) -> &'f FontLook {
    match spans.split_first() {
        Some((first, rest)) if rest.iter().all(|span| span.font == first.font) => &first.font,
        _ => styled,
    }
}

/// The runs of a paragraph's text whose spans are `spans` and whose font is `base`, or none when
/// all of its text is in that font without a field.
pub(crate) fn runs(spans: &[TextSpan], base: &FontLook) -> Option<Vec<RunReply>> {
    let plain = |span: &TextSpan| span.field.is_none() && span.font == *base;
    if spans.iter().all(plain) {
        return None;
    }
    Some(
        (spans.iter())
            .map(|span| RunReply {
                text: span.text.clone(),
                field: span.field.map(FieldKind::name),
                font: FontReply::of(&span.font, Some(base)),
            })
            .collect(),
    )
}

/// The list that numbers a paragraph.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct ListReply {
    /// The list's ID (w:numId).
    num_id: u32,
    /// The level, from 0 (w:ilvl).
    level: usize,
    /// The label as Word shows it, such as "1." or "•", or {PICTURE} for a picture bullet.
    /// None in a header or a footer, whose labels count on from the body's text on each page,
    /// which only the layout gives.
    label: Option<String>,
}

impl ListReply {
    /// The reply of `item`.
    pub(crate) fn of(item: &ListItem) -> Self {
        Self {
            num_id: item.list.get(),
            level: item.level,
            label: item.label.clone(),
        }
    }
}

/// The sides of a paragraph's, a table's or a cell's borders that are set, each as its line's
/// style, width and color, such as "single 0.5pt auto", or "none".
#[derive(Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct Sides {
    /// The top side.
    #[serde(skip_serializing_if = "Option::is_none")]
    top: Option<String>,
    /// The left side.
    #[serde(skip_serializing_if = "Option::is_none")]
    left: Option<String>,
    /// The bottom side.
    #[serde(skip_serializing_if = "Option::is_none")]
    bottom: Option<String>,
    /// The right side.
    #[serde(skip_serializing_if = "Option::is_none")]
    right: Option<String>,
    /// The line between paragraphs of a group with the same borders.
    #[serde(skip_serializing_if = "Option::is_none")]
    between: Option<String>,
    /// The lines between the rows of a table.
    #[serde(skip_serializing_if = "Option::is_none")]
    inside_h: Option<String>,
    /// The lines between the columns of a table.
    #[serde(skip_serializing_if = "Option::is_none")]
    inside_v: Option<String>,
}

impl Sides {
    /// The sides `sides`.
    pub(crate) fn of(sides: &[(BorderSide, Option<BorderLine>)]) -> Self {
        let mut out = Self::default();
        for (side, line) in sides {
            let slot = match side {
                BorderSide::Top => &mut out.top,
                BorderSide::Left => &mut out.left,
                BorderSide::Bottom => &mut out.bottom,
                BorderSide::Right => &mut out.right,
                BorderSide::Between => &mut out.between,
                BorderSide::InsideHorizontal => &mut out.inside_h,
                BorderSide::InsideVertical => &mut out.inside_v,
                _ => continue,
            };
            *slot = Some(line.as_ref().map_or_else(|| "none".to_owned(), border));
        }
        out
    }
}

/// A cell of a table that spans columns, takes part in a vertical merge, or has a fill or
/// borders of its own.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "mcp", derive(schemars::JsonSchema))]
pub(crate) struct CellReply {
    /// Its address, such as t1/r2/c3.
    address: String,
    /// The number of grid columns that it spans (w:gridSpan), when more than one.
    #[serde(skip_serializing_if = "Option::is_none")]
    columns: Option<usize>,
    /// restart for the first cell of vertically merged cells, continue for a cell that the cell
    /// above takes in (w:vMerge).
    #[serde(skip_serializing_if = "Option::is_none")]
    merge: Option<&'static str>,
    /// Its fill as RRGGBB: its own, or that of its table style's regions.
    #[serde(skip_serializing_if = "Option::is_none")]
    shading: Option<String>,
    /// The sides of its borders that it sets itself (w:tcBorders).
    #[serde(skip_serializing_if = "is_default")]
    borders: Sides,
}

/// The cells of `cells` that have something to show, as [`CellReply`] says.
pub(crate) fn cells(cells: &[CellFormat]) -> Vec<CellReply> {
    (cells.iter())
        .map(|cell| CellReply {
            address: cell.address.to_string(),
            columns: Some(cell.columns.get()).filter(|columns| *columns > 1),
            merge: cell.merge.map(Merge::name),
            shading: cell.shading.map(hex),
            borders: Sides::of(&cell.borders),
        })
        .filter(|cell| {
            cell.columns.is_some()
                || cell.merge.is_some()
                || cell.shading.is_some()
                || !is_default(&cell.borders)
        })
        .collect()
}

/// Whether `value` gives nothing: no property of a paragraph or a font, or no side of a border.
pub(crate) fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// `value` where it differs from `base`, or where there is no base.
fn changed<T: PartialEq + Copy>(value: T, base: Option<T>) -> Option<T> {
    (base.as_ref() != Some(&value)).then_some(value)
}

/// An indent in points or in characters, one of them or none.
type Measure = (Option<f64>, Option<f64>);

/// The indent `indent` in points or in characters.
fn indent(indent: Option<Indent>) -> Measure {
    match indent {
        Some(Indent::Length(length)) => (Some(length.points_f64()), None),
        Some(Indent::Characters(count)) => (None, Some(hundredths(count))),
        _ => (None, None),
    }
}

/// The first line's indent `indent`, below zero for a hanging indent: the first line's and the
/// hanging indent, each in points and in characters.
fn first_line(indent: Option<Indent>) -> (Measure, Measure) {
    match indent {
        Some(Indent::Length(length)) if length < Length::ZERO => {
            ((None, None), (Some(-length.points_f64()), None))
        }
        Some(Indent::Characters(count)) if count < 0 => {
            ((None, None), (None, Some(hundredths(-count))))
        }
        indent => (self::indent(indent), (None, None)),
    }
}

/// The space `spacing` in points, in lines, or as Word's choice.
fn spacing(spacing: Option<Spacing>) -> (Option<f64>, Option<f64>, Option<bool>) {
    match spacing {
        Some(Spacing::Length(length)) => (Some(length.points_f64()), None, None),
        Some(Spacing::Lines(lines)) => (None, Some(hundredths(lines)), None),
        Some(Spacing::Auto) => (None, None, Some(true)),
        _ => (None, None, None),
    }
}

/// The line spacing `line` as a multiple, an exact height or a least height.
fn line(line: Option<LineSpacing>) -> (Option<f64>, Option<f64>, Option<f64>) {
    match line {
        Some(LineSpacing::Auto(share)) => (Some(share_of_line(share)), None, None),
        Some(LineSpacing::Exact(length)) => (None, Some(length.points_f64()), None),
        Some(LineSpacing::AtLeast(length)) => (None, None, Some(length.points_f64())),
        None => (None, None, None),
    }
}

/// A count of hundredths as a number.
fn hundredths(count: i32) -> f64 {
    f64::from(count) / 100.0
}

/// A line spacing of `share` 240ths of a line as a multiple of single lines.
#[expect(
    clippy::cast_precision_loss,
    reason = "a line spacing in 240ths is far below 2^52"
)]
fn share_of_line(share: i64) -> f64 {
    share as f64 / 240.0
}

/// A fill: the color as RRGGBB, or none.
fn fill(color: Option<[u8; 3]>) -> String {
    color.map_or_else(|| "none".to_owned(), hex)
}

/// A color as RRGGBB.
fn hex([red, green, blue]: [u8; 3]) -> String {
    format!("{red:02X}{green:02X}{blue:02X}")
}

/// The line of a border's side, such as "single 0.5pt auto".
fn border(line: &BorderLine) -> String {
    let color = line.color.map_or_else(|| "auto".to_owned(), hex);
    format!(
        "{} {}pt {color}",
        line.style.name(),
        line.width.points_f64()
    )
}
