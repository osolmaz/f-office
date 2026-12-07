//! The data labels of a drawn chart's bars where the target's quirk `ChartDataLabels` is
//! `OuterEnd`, and the labels of its axes where the target's quirk `ChartPlotArea` is
//! `FontLines`:
//! the value labels, whose width at the label size ends at one place before the plot area and
//! which stand at their values, and the category labels, each centered by that width in its
//! category width below the plot area. The glyphs of a label step by their advances at the
//! label size in the markup and are drawn at the size on the device.

use f_office_drawingml::color::{DrawColor, on_white};
use f_office_drawingml::theme::ShapeTheme;
use f_office_fonts::FontId;
use f_office_paint::{Glyph, GlyphRun, Item, Rgb};
use f_office_units::{Edges, Length};

use super::bars::{BarSpans, stacked_line_values};
use super::legend::{KeyFill, filled_key_item};
use super::wrap::{WrapOutcome, WrapRules, wrap_text};
use super::{
    Across, BarDirection, Clusters, LabelLines, ONE, ValueAxis, chart_props, marker_size, share,
};
use crate::chart::{
    Columns, DataLabelPosition, DataLabelText, Decimal, LabelFormat, LabelPiece, LineLook,
    PointLabelLayout, PointLabelOverride, RichLabelParagraph, RichLabelPart, SecondaryValueAxis,
    SeriesLabels,
};
use crate::layout::{Layout, decisions};
use crate::params::{
    CHART_DATA_LABEL_GAP, CHART_LABEL_KEY_GAP, CHART_LABEL_KEY_LEAD, CHART_LEGEND_KEY,
    CHART_LINE_DATA_LABEL_MARKER_MIN,
};
use crate::props::RunProps;

impl Layout<'_> {
    /// The labels of the chart's value axis unless it is deleted and of the axis across
    /// (`across`): the category labels below `plot.bottom` (when the category axis crosses at the
    /// value axis' lowest value or the labels stand low) or below `crossing` inside the plot area
    /// (when the category axis crosses inside and its labels stand next to it), or a scatter
    /// chart's x labels ([`Self::x_labels`]); and whether they are all the labels of the two axes.
    pub(super) fn axis_labels(
        &mut self,
        chart: &Columns,
        (axis, secondary, across): (&ValueAxis, Option<&ValueAxis>, Across<'_>),
        (plot, crossing, frame): (Edges<Length>, Length, Edges<Length>),
    ) -> (Vec<Item>, bool) {
        let (Some(lines), Some(value_lines)) = (self.label_lines(chart), self.value_lines(chart))
        else {
            return (Vec::new(), false);
        };
        let (mut items, mut all) = self.shown_value_labels(chart, axis, plot, value_lines);
        if let (Some(sec), Some(sec_axis)) = (chart.secondary_axis.as_deref(), secondary) {
            let (sec_items, sec_all) =
                self.shown_secondary_value_labels(chart, sec, sec_axis, plot);
            items.extend(sec_items);
            all &= sec_all;
        }
        if chart.axis_forms.category_hidden || chart.data_table.is_some() {
            return (items, all);
        }
        if let Across::Values(x_axis, _) = across {
            let general = LabelFormat::all_digits();
            let x_labels = (axis.crossing == axis.low)
                .then(|| self.x_labels(chart, (&x_axis, &general, chart.label_size), plot, lines))
                .flatten();
            all &= x_labels.is_some();
            items.extend(x_labels.into_iter().flatten());
        } else {
            // A chart without cached category names shows numbers, which these rules do not
            // draw.
            let anchor = if axis.crossing == axis.low || chart.axis_forms.low_labels {
                plot.bottom
            } else {
                crossing
            };
            let categories = self.category_labels(chart, (plot, anchor, frame), lines);
            all &= categories.is_some();
            items.extend(categories.into_iter().flatten());
        }
        (items, all)
    }

    /// The value labels ([`Self::value_labels`]) and whether each label of the axis has one,
    /// or none for a deleted value axis, which draws no labels.
    pub(super) fn shown_value_labels(
        &mut self,
        chart: &Columns,
        axis: &ValueAxis,
        plot: Edges<Length>,
        lines: LabelLines,
    ) -> (Vec<Item>, bool) {
        if chart.axis_forms.value_deleted {
            return (Vec::new(), true);
        }
        let labels = self.value_labels(chart, axis, plot, lines);
        let all = labels.len() == axis.labels().count();
        (labels, all)
    }

    /// Left-aligned labels of a combination chart's secondary right value axis, starting one label
    /// gap right of `plot.right`.
    fn shown_secondary_value_labels(
        &mut self,
        chart: &Columns,
        sec: &SecondaryValueAxis,
        axis: &ValueAxis,
        plot: Edges<Length>,
    ) -> (Vec<Item>, bool) {
        if sec.labels_hidden {
            return (Vec::new(), true);
        }
        let props = chart_props(chart, sec.label_size);
        let Some(lines) = self.lines_of(&props) else {
            return (Vec::new(), false);
        };
        let (Some(gap), Some(down)) = (lines.label_gap(), lines.value_baseline()) else {
            return (Vec::new(), false);
        };
        let color = self.label_color(sec.label_fill.as_ref());
        let x = plot.right + gap;
        let labels: Vec<Item> = axis
            .labels()
            .filter_map(|value| {
                let (shaped, own) = self.written_text(&props, (&sec.format, value))?;
                let y = axis.along((plot.bottom, plot.top), value)?;
                shaped.item(x, y + down, own.unwrap_or(color))
            })
            .collect();
        let all = labels.len() == axis.labels().count();
        (labels, all)
    }

    /// One label for each value of the axis' labels, in the chart's label format
    /// ([`Columns::value_format`]), none when the target does not write it: it starts its width
    /// at the label size before the labels' gap before the plot area, and its baseline lies
    /// [`LabelLines::value_baseline`] below the exact place of its value, not the place on the
    /// device of its gridline.
    fn value_labels(
        &mut self,
        chart: &Columns,
        axis: &ValueAxis,
        plot: Edges<Length>,
        lines: LabelLines,
    ) -> Vec<Item> {
        let (Some(gap), Some(down), Some(format)) = (
            lines.label_gap(),
            lines.value_baseline(),
            chart.value_format.as_ref(),
        ) else {
            return Vec::new();
        };
        let end = plot.left - gap;
        let color = self.label_color(chart.value_label_fill.as_ref());
        let props = chart_props(chart, chart.value_label_size);
        axis.labels()
            .filter_map(|value| {
                let at = axis.along((plot.bottom, plot.top), value)?;
                self.value_label(&props, (format, value), color, |room| {
                    Some((end - room, at + down))
                })
            })
            .collect()
    }

    /// Shapes one resolved data label, computes its automatic place through `auto_place`,
    /// applies any per-point manual layout, and pushes its painted items into `items`: the
    /// legend key in `key_fill` where the label shows it ([`LabelKey`]), and its text. `None`
    /// when the label shows a key and `key_fill` is `None`.
    pub(super) fn push_resolved_label(
        &mut self,
        items: &mut Vec<Item>,
        (labels, point, key_fill): (&DataLabelText, &LabelPoint<'_>, Option<KeyFill<'_>>),
        (layout, frame): (PointLabelLayout, Edges<Length>),
        auto_place: impl FnOnce(Length, i64, LabelLines) -> Option<(Length, Length)>,
    ) -> Option<()> {
        let label = self.shaped_label((labels, point), (frame.right - frame.left, key_fill))?;
        let placed = auto_place(label.width(), label.line_count, label.lines)?;
        let place = apply_point_layout(placed, layout, frame, (labels.insets, label.lines))?;
        label.push(items, place, &self.shaper.theme().shapes)
    }

    /// The data label `labels` of the point `point`, shaped into its lines in a chart frame
    /// `frame_width` wide ([`Self::data_label_lines`]), with its legend key painted by
    /// `key_fill` ([`LabelKey::shown`]). `None` when a line cannot be shaped, or the label shows
    /// a key without a paint.
    pub(super) fn shaped_label<'a>(
        &mut self,
        (labels, point): (&DataLabelText, &LabelPoint<'_>),
        (frame_width, key_fill): (Length, Option<KeyFill<'a>>),
    ) -> Option<ShapedLabel<'a>> {
        let props = data_label_props(labels);
        let lines = self.lines_of(&props)?;
        let color = self.label_color(labels.fill.as_ref());
        let shaped = self.data_label_lines(&props, labels, point, frame_width)?;
        let max_width = shaped.iter().flatten().map(|(t, _)| t.width()).max()?;
        Some(ShapedLabel {
            line_count: i64::try_from(shaped.len()).ok()?,
            key: LabelKey::shown(labels, key_fill, lines)?,
            shaped,
            lines,
            color,
            max_width,
        })
    }

    /// The data labels of the series of a bar or column chart whose data labels show their
    /// values ([`SeriesLabels::Values`]): at the outer end of each bar for a clustered chart
    /// ([`data_label_place`]), and centered inside each bar segment for a stacked or
    /// 100%-stacked chart ([`centered_data_label_place`]), the bar's place in the plot area
    /// `plot` as [`Self::bars`] gives it before the device for bars that run in the direction
    /// `direction`. `None` when a label needs more than one face or a bar has no place.
    pub(super) fn data_labels(
        &mut self,
        chart: &Columns,
        (gap, overlap): (i64, i64),
        (axis, direction): (&ValueAxis, BarDirection),
        (plot, frame): (Edges<Length>, Edges<Length>),
    ) -> Option<Vec<Item>> {
        let clusters = Clusters::of(chart, (gap, overlap), direction.run(plot))?;
        let spans = BarSpans::of(chart)?;
        let half = clusters.thickness.div_toward_zero(2);
        let mut items = Vec::new();
        for (index, one) in (0_i64..).zip(chart.bar_series()) {
            let SeriesLabels::Values(series_labels) = &one.labels else {
                continue;
            };
            for (category, value) in (0_i64..).zip(&one.values) {
                let Some(value) = *value else {
                    continue;
                };
                let cat_idx = usize::try_from(category).ok()?;
                let Some((labels, rich_lines, layout)) =
                    resolve_point_label(series_labels, cat_idx)
                else {
                    continue;
                };
                let start = direction.at(plot, clusters.start((category, index))?);
                let key_fill = KeyFill::of_point(&one.fill, cat_idx);
                let point = LabelPoint {
                    series_name: one.name.as_deref(),
                    category_name: category_name_at(chart, cat_idx),
                    category_index: cat_idx,
                    value,
                    percent: None,
                    rich_lines,
                };
                self.push_resolved_label(
                    &mut items,
                    (labels, &point, key_fill),
                    (layout, frame),
                    |max_width, line_count, lines| {
                        bar_data_label_place(
                            (axis, direction, plot),
                            (start, half),
                            (&spans, index, category, value),
                            (labels.position, max_width, line_count),
                            (labels.insets, lines),
                        )
                    },
                )?;
            }
        }
        Some(items)
    }

    /// The data labels of the line series of a line or combo chart whose data labels show their
    /// values ([`SeriesLabels::Values`]): placed relative to each point `(x, y)` at `ctr`, `t`,
    /// `b`, `l`, or `r` (`Default` = `r`), offset by half of `max(marker_size,
    /// CHART_LINE_DATA_LABEL_MARKER_MIN)` plus [`CHART_DATA_LABEL_GAP`].
    pub(super) fn line_data_labels(
        &mut self,
        chart: &Columns,
        looks: &[LineLook],
        axis: &ValueAxis,
        (plot, frame): (Edges<Length>, Edges<Length>),
    ) -> Option<Vec<Item>> {
        let stacked = stacked_line_values(chart)?;
        let offset = chart.bar_series().len();
        let mut items = Vec::new();
        for (index, (one, look)) in chart.line_series().iter().zip(looks).enumerate() {
            let SeriesLabels::Values(series_labels) = &one.labels else {
                continue;
            };
            let clearance = line_label_clearance(look, &self.shaper.theme().shapes);
            let plotted = stacked
                .get(index)
                .map_or(one.values.as_slice(), Vec::as_slice);
            for (category, (value, place_value)) in
                (0_i64..).zip(one.values.iter().zip(plotted.iter()))
            {
                let (Some(value), Some(place_value)) = (*value, *place_value) else {
                    continue;
                };
                let cat_idx = usize::try_from(category).ok()?;
                let Some((labels, rich_lines, layout)) =
                    resolve_point_label(series_labels, cat_idx)
                else {
                    continue;
                };
                let (_, x) =
                    self.point_across(chart, Across::Bands, plot, (offset + index, category))?;
                let y = axis.along((plot.bottom, plot.top), place_value)?;
                let point = LabelPoint {
                    series_name: one.name.as_deref(),
                    category_name: category_name_at(chart, cat_idx),
                    category_index: cat_idx,
                    value,
                    percent: None,
                    rich_lines,
                };
                self.push_resolved_label(
                    &mut items,
                    (labels, &point, None),
                    (layout, frame),
                    |max_width, line_count, lines| {
                        line_data_label_place(
                            (x, y),
                            (labels.position, clearance),
                            (max_width, line_count),
                            (labels.insets, lines),
                        )
                    },
                )?;
            }
        }
        Some(items)
    }

    /// Shapes one point's data label into one or more lines according to `point.rich_lines` or
    /// `labels.parts`. Both custom rich-text labels (expanding `<a:fld>` fields) and part-built
    /// labels break at `\n` and wrap each non-empty line as the target's quirk `ChartLabelWrap`
    /// says in a chart frame `frame_width` wide ([`Self::label_rows`]). Empty rich-text
    /// paragraphs produce `None` slots so they occupy one line height in vertical centering
    /// without emitting glyphs.
    pub(super) fn data_label_lines(
        &mut self,
        props: &RunProps,
        labels: &DataLabelText,
        point: &LabelPoint<'_>,
        frame_width: Length,
    ) -> Option<Vec<LabelLine>> {
        let sides = labels.insets.left + labels.insets.right;
        let wrap = decisions::chart_label_wrap(&self.context.quirks, frame_width, sides);
        if let Some(rich) = point.rich_lines {
            return self.shape_rich_label_lines(props, (labels, point, rich), wrap);
        }
        if labels.parts.is_value_only() {
            return Some(vec![Some(
                self.written_text(props, (&labels.format, point.value))?,
            )]);
        }
        let (joined, own_color) = format_label_parts(labels, point)?;
        let mut shaped = Vec::new();
        for raw_line in joined.split('\n') {
            let line = raw_line.trim_end_matches('\r');
            for row in self.label_rows(props, line, wrap)? {
                shaped.push(Some((self.chart_text(props, &row)?, own_color)));
            }
        }
        (!shaped.is_empty()).then_some(shaped)
    }

    /// Expands, splits, wraps, and shapes the paragraphs of a custom rich-text data label.
    fn shape_rich_label_lines(
        &mut self,
        props: &RunProps,
        (labels, point, rich): (&DataLabelText, &LabelPoint<'_>, &[RichLabelParagraph]),
        wrap: Option<Length>,
    ) -> Option<Vec<LabelLine>> {
        let mut shaped = Vec::with_capacity(rich.len());
        for para in rich {
            let (expanded, own_color) = expand_rich_paragraph(para, labels, point)?;
            for raw_line in expanded.split('\n') {
                let line = raw_line.trim_end_matches(['\r', ' ']);
                if line.is_empty() {
                    shaped.push(None);
                } else {
                    for row in self.label_rows(props, line, wrap)? {
                        shaped.push(Some((self.chart_text(props, &row)?, own_color)));
                    }
                }
            }
        }
        shaped.iter().any(Option::is_some).then_some(shaped)
    }

    /// The rows of one line of a data label's text: the line wrapped at its spaces into rows
    /// whose width at the label's size is at most `wrap` ([`wrap_text`]), or the line itself
    /// without a width, without a space, or when one of its words alone is wider.
    fn label_rows(
        &mut self,
        props: &RunProps,
        line: &str,
        wrap: Option<Length>,
    ) -> Option<Vec<String>> {
        let Some(width) = wrap.filter(|_| line.contains(' ')) else {
            return Some(vec![line.to_owned()]);
        };
        let wrap = wrap_text(line, width, WrapRules::CATEGORY_OR_DATA, |text| {
            if text.is_empty() {
                return Some(Length::ZERO);
            }
            Some(self.chart_text(props, text)?.width())
        })?;
        Some(match wrap {
            WrapOutcome::Lines(wrapped) => wrapped.lines,
            WrapOutcome::Wider => vec![line.to_owned()],
        })
    }

    /// The color of a label's text: its fill, or black for the automatic color.
    pub(super) fn label_color(&self, fill: Option<&DrawColor>) -> Rgb {
        let theme = &self.shaper.theme().shapes;
        fill.and_then(|fill| fill.resolve(&theme.colors))
            .map_or(Rgb::BLACK, |(rgb, alpha)| on_white(rgb, alpha))
    }

    /// The glyph run of a label's `text` in the chart's font at the label size, drawn at the
    /// size on the device ([`Self::chart_text`]); `place` gives, from its width, where the first
    /// glyph starts and the baseline, or `None` when the label is not drawn.
    pub(super) fn chart_label(
        &mut self,
        chart: &Columns,
        text: &str,
        color: Rgb,
        place: impl FnOnce(Length) -> Option<(Length, Length)>,
    ) -> Option<Item> {
        let shaped = self.chart_text(&chart_props(chart, chart.label_size), text)?;
        let (x, baseline) = place(shaped.width())?;
        shaped.item(x, baseline, color)
    }

    /// The label of `value` in the label format `format` in the look `props`, placed by
    /// `place` from its width and drawn in `color`, or in the color that the format's section
    /// names ([`Self::written_text`]).
    pub(super) fn value_label(
        &mut self,
        props: &RunProps,
        (format, value): (&LabelFormat, Decimal),
        color: Rgb,
        place: impl FnOnce(Length) -> Option<(Length, Length)>,
    ) -> Option<Item> {
        let (shaped, own) = self.written_text(props, (format, value))?;
        let (x, baseline) = place(shaped.room())?;
        shaped.item(x, baseline, own.unwrap_or(color))
    }

    /// The text of `value` in the label format `format` in the look `props`, as
    /// [`LabelFormat::write`] writes it: its text pieces in one chart text, each blank as wide
    /// as a space, whatever its character, before the text, between its pieces or after it
    /// (its trail), with the color that the format's section names, if any. `None` when the
    /// format does not write the value, or when the text has no glyphs or needs more than one
    /// face.
    pub(super) fn written_text(
        &mut self,
        props: &RunProps,
        (format, value): (&LabelFormat, Decimal),
    ) -> Option<(ChartText, Option<Rgb>)> {
        let written = format.write(value)?;
        let mut text: Option<ChartText> = None;
        let mut blank = Length::ZERO;
        for piece in &written.pieces {
            match piece {
                // The target leaves the room of a space for the blank of any character.
                LabelPiece::Blank(_) => blank += self.chart_text(props, " ")?.width(),
                LabelPiece::Text(own) => {
                    let mut next = self.chart_text(props, own)?;
                    next.lead = blank;
                    blank = Length::ZERO;
                    text = Some(match text {
                        Some(before) => before.joined(next)?,
                        None => next,
                    });
                }
            }
        }
        let mut text = text?;
        text.trail = blank;
        Some((text, written.color))
    }

    /// A chart text in the look `props`: its glyphs step by their advances in the font at the
    /// size in the markup, not at the drawn size. A part of a ligature draws nothing and takes
    /// no room: its character follows the character of the glyph before it in that glyph's
    /// text. `None` when the text has no glyphs or needs more than one face.
    pub(super) fn chart_text(&mut self, props: &RunProps, text: &str) -> Option<ChartText> {
        let mut measured = Vec::new();
        self.shaper.measure(props, text, &mut measured);
        let first = measured.first()?.face;
        if measured.iter().any(|glyph| glyph.face != first) {
            return None;
        }
        let face = *self.shaper.faces().get(first)?;
        let per_em = i64::from(face.metrics.units_per_em.max(1));
        let (mut glyphs, mut advances) = (Vec::<(u32, String)>::new(), Vec::new());
        for glyph in &measured {
            if let Some((_, text)) = glyphs.last_mut().filter(|_| glyph.part) {
                text.push(glyph.ch);
                continue;
            }
            let units = self.shaper.font_advance(face.font, glyph.id)?;
            let advance = face.size.checked_mul(i64::from(units))?;
            advances.push(advance.div_toward_zero(per_em));
            glyphs.push((glyph.id, glyph.ch.to_string()));
        }
        Some(ChartText {
            font: face.font,
            size: self.device.snap(face.size),
            glyphs,
            advances,
            lead: Length::ZERO,
            trail: Length::ZERO,
        })
    }
}

/// Clearance from a line point's center to its data label's text box: half of the marker size
/// (floored at [`CHART_LINE_DATA_LABEL_MARKER_MIN`]) plus [`CHART_DATA_LABEL_GAP`].
fn line_label_clearance(look: &LineLook, theme: &f_office_drawingml::theme::ShapeTheme) -> Length {
    let diameter = look
        .marker
        .as_ref()
        .and_then(|marker| marker_size(marker, theme))
        .unwrap_or(Length::ZERO)
        .max(CHART_LINE_DATA_LABEL_MARKER_MIN);
    diameter.div_toward_zero(2) + CHART_DATA_LABEL_GAP
}

/// Context of one data point used to build multi-part or custom rich-text data label lines.
pub(super) struct LabelPoint<'a> {
    pub(super) series_name: Option<&'a str>,
    pub(super) category_name: Option<&'a str>,
    pub(super) category_index: usize,
    pub(super) value: Decimal,
    pub(super) percent: Option<String>,
    pub(super) rich_lines: Option<&'a [RichLabelParagraph]>,
}

/// Resolves the effective label specification, optional rich-text paragraphs, and manual layout
/// for point `index`, returning `None` if this point's label is deleted or hidden.
pub(super) fn resolve_point_label(
    labels: &DataLabelText,
    index: usize,
) -> Option<(
    &DataLabelText,
    Option<&[RichLabelParagraph]>,
    PointLabelLayout,
)> {
    if let Some((_, over)) = labels.point_overrides.iter().find(|(i, _)| *i == index) {
        return match over {
            PointLabelOverride::Deleted => None,
            PointLabelOverride::Custom(spec) => {
                Some((&spec.label, spec.rich_lines.as_deref(), spec.layout))
            }
        };
    }
    labels
        .show_default
        .then_some((labels, None, PointLabelLayout::Automatic))
}

/// Applies a per-point manual layout (`Offset` or `Edge`) in chart-frame fractions to the
/// automatic `(box_x, top_baseline)` text anchor.
pub(super) fn apply_point_layout(
    (box_x, top_baseline): (Length, Length),
    layout: PointLabelLayout,
    frame: Edges<Length>,
    (insets, lines): (Edges<Length>, LabelLines),
) -> Option<(Length, Length)> {
    let frame_w = frame.right - frame.left;
    let frame_h = frame.bottom - frame.top;
    match layout {
        PointLabelLayout::Automatic => Some((box_x, top_baseline)),
        PointLabelLayout::Offset { dx, dy } => Some((
            box_x + share(frame_w, dx, ONE)?,
            top_baseline + share(frame_h, dy, ONE)?,
        )),
        PointLabelLayout::Edge { x, y } => Some((
            frame.left + share(frame_w, x, ONE)? + insets.left,
            frame.top + share(frame_h, y, ONE)? + insets.top + lines.single_top,
        )),
    }
}

/// Returns the cached category name at `index`, if present.
pub(super) fn category_name_at(chart: &Columns, index: usize) -> Option<&str> {
    chart
        .category_names
        .as_deref()
        .and_then(|names| names.get(index))
        .map(String::as_str)
}

/// Formats `value` through `format` into a plain string (each blank as one space) and its
/// optional section color.
pub(super) fn written_plain_text(
    format: &LabelFormat,
    value: Decimal,
) -> Option<(String, Option<Rgb>)> {
    let written = format.write(value)?;
    let mut text = String::new();
    for piece in &written.pieces {
        match piece {
            LabelPiece::Blank(_) => text.push(' '),
            LabelPiece::Text(part) => text.push_str(part),
        }
    }
    Some((text, written.color))
}

/// Joins the enabled label parts for `point` in OOXML order (`serName`, `catName`, `val`,
/// `percent`) using `labels.parts.effective_separator()`.
fn format_label_parts(
    labels: &DataLabelText,
    point: &LabelPoint<'_>,
) -> Option<(String, Option<Rgb>)> {
    let parts_cfg = &labels.parts;
    let mut pieces = Vec::new();
    let mut own_color = None;
    if parts_cfg.show_ser_name {
        pieces.push(point.series_name?.to_owned());
    }
    if parts_cfg.show_cat_name {
        let cat = point
            .category_name
            .map_or_else(|| (point.category_index + 1).to_string(), str::to_owned);
        pieces.push(cat);
    }
    if parts_cfg.show_val {
        let (val_text, color) = written_plain_text(&labels.format, point.value)?;
        own_color = color;
        pieces.push(val_text);
    }
    if parts_cfg.percent.is_shown() {
        pieces.push(point.percent.clone()?);
    }
    (!pieces.is_empty()).then(|| (pieces.join(parts_cfg.effective_separator()), own_color))
}

/// Expands one custom rich-text paragraph `para` for `point`, substituting dynamic `<a:fld>`
/// parts (`VALUE`, `CATEGORYNAME`, `PERCENTAGE`, `SERIESNAME`) alongside literal text runs.
fn expand_rich_paragraph(
    para: &RichLabelParagraph,
    labels: &DataLabelText,
    point: &LabelPoint<'_>,
) -> Option<(String, Option<Rgb>)> {
    let mut text = String::new();
    let mut own_color = None;
    for part in &para.parts {
        match part {
            RichLabelPart::Text(literal) => text.push_str(literal),
            RichLabelPart::Value => {
                let (val_text, color) = written_plain_text(&labels.format, point.value)?;
                own_color = color;
                text.push_str(&val_text);
            }
            RichLabelPart::CategoryName => {
                if let Some(cat) = point.category_name {
                    text.push_str(cat);
                } else {
                    text.push_str(&(point.category_index + 1).to_string());
                }
            }
            RichLabelPart::Percentage => text.push_str(point.percent.as_deref()?),
            RichLabelPart::SeriesName => text.push_str(point.series_name?),
        }
    }
    Some((text, own_color))
}

/// One shaped line of a data label (or `None` for an empty paragraph line that occupies vertical
/// height without emitting glyphs), paired with its optional format-section color.
pub(super) type LabelLine = Option<(ChartText, Option<Rgb>)>;

/// A data label's text shaped into its lines, with the lines of its face, its color, its widest
/// line and its legend key ([`Layout::shaped_label`]).
pub(super) struct ShapedLabel<'a> {
    /// Each line's text (or `None` for an empty paragraph line), with its own color where it has one.
    shaped: Vec<LabelLine>,
    /// The lines of the label's face.
    pub(super) lines: LabelLines,
    /// The color of a line without its own.
    color: Rgb,
    /// The width of the widest line.
    max_width: Length,
    /// The number of lines.
    pub(super) line_count: i64,
    /// The legend key left of the text.
    key: LabelKey<'a>,
}

impl ShapedLabel<'_> {
    /// The width of the label's line: its key's and its widest line's.
    pub(super) fn width(&self) -> Length {
        self.key.width() + self.max_width
    }

    /// Appends the key and the lines of the label, painted against `theme`, whose line starts
    /// at `place`'s first part and whose first baseline lies at its second.
    pub(super) fn push(
        self,
        items: &mut Vec<Item>,
        place: (Length, Length),
        theme: &ShapeTheme,
    ) -> Option<()> {
        push_label_lines(
            items,
            self.shaped,
            place,
            (self.max_width, self.lines),
            (self.color, self.key, theme),
        )
    }
}

/// Emits the label's legend key `key` at the line's start `box_x`, painted against `theme`
/// ([`LabelKey::push`]), and one glyph run per non-empty line in `shaped`, horizontally centered
/// inside `max_width` from the key's width right of `box_x`, stepping downward by the single line
/// of `lines` from `top_baseline`.
fn push_label_lines(
    items: &mut Vec<Item>,
    shaped: Vec<LabelLine>,
    (box_x, top_baseline): (Length, Length),
    (max_width, lines): (Length, LabelLines),
    (color, key, theme): (Rgb, LabelKey<'_>, &ShapeTheme),
) -> Option<()> {
    key.push(items, (box_x, top_baseline), (lines, theme))?;
    let text_x = box_x + key.width();
    for (line_idx, slot) in (0_i64..).zip(shaped) {
        let Some((text, own)) = slot else {
            continue;
        };
        let x = text_x + (max_width - text.width()).div_toward_zero(2);
        let baseline = top_baseline + lines.single_line.checked_mul(line_idx)?;
        items.push(text.item(x, baseline, own.unwrap_or(color))?);
    }
    Some(())
}

/// Places one line point's data label relative to `(x, y)` at `position` (`Default` = `Right`).
fn line_data_label_place(
    (x, y): (Length, Length),
    (position, clearance): (DataLabelPosition, Length),
    (width, line_count): (Length, i64),
    (insets, lines): (Edges<Length>, LabelLines),
) -> Option<(Length, Length)> {
    let text_height = lines.single_line.checked_mul(line_count)?;
    let extra_height = lines.single_line.checked_mul(line_count - 1)?;
    let x_room = insets.left + width + insets.right;
    let y_room = insets.top + text_height + insets.bottom;
    let center_x = x - x_room.div_toward_zero(2) + insets.left;
    let center_y = y - y_room.div_toward_zero(2) + insets.top + lines.single_top;
    let place = match position {
        DataLabelPosition::Center => (center_x, center_y),
        DataLabelPosition::Right | DataLabelPosition::Default => {
            (x + clearance + insets.left, center_y)
        }
        DataLabelPosition::Left => (x - clearance - insets.right - width, center_y),
        DataLabelPosition::Top => (
            center_x,
            y - clearance - insets.top - (lines.line - lines.top) - extra_height,
        ),
        DataLabelPosition::Bottom => (center_x, y + clearance + insets.top + lines.single_top),
        _ => return None,
    };
    Some(place)
}

/// Places one bar's data label at `position` (`Default` resolves to `OutsideEnd` for clustered
/// bars and `Center` for stacked/100%-stacked bars).
fn bar_data_label_place(
    (axis, direction, plot): (&ValueAxis, BarDirection, Edges<Length>),
    bar_run: (Length, Length),
    (spans, series, category, value): (&BarSpans, i64, i64, Decimal),
    (position, width, line_count): (DataLabelPosition, Length, i64),
    box_look: (Edges<Length>, LabelLines),
) -> Option<(Length, Length)> {
    let (from, to, resolved) = match spans {
        BarSpans::Clustered => (
            axis.crossing,
            value,
            if position == DataLabelPosition::Default {
                DataLabelPosition::OutsideEnd
            } else {
                position
            },
        ),
        BarSpans::Stacked(segments) => {
            let (from, to) = segments.get(series, category)?;
            (
                from,
                to,
                if position == DataLabelPosition::Default {
                    DataLabelPosition::Center
                } else {
                    position
                },
            )
        }
    };
    let span = direction.values(plot);
    let from_px = axis.along(span, from)?;
    let to_px = axis.along(span, to)?;
    let beyond = to >= from;
    let place = match resolved {
        DataLabelPosition::OutsideEnd => data_label_place(
            direction,
            bar_run,
            (to_px, beyond),
            (width, line_count),
            box_look,
        )?,
        DataLabelPosition::InsideEnd => data_label_place(
            direction,
            bar_run,
            (to_px, !beyond),
            (width, line_count),
            box_look,
        )?,
        DataLabelPosition::InsideBase => data_label_place(
            direction,
            bar_run,
            (from_px, beyond),
            (width, line_count),
            box_look,
        )?,
        DataLabelPosition::Center => {
            let value_mid = from_px + (to_px - from_px).div_toward_zero(2);
            centered_data_label_place(direction, bar_run, value_mid, (width, line_count), box_look)?
        }
        _ => return None,
    };
    Some(place)
}

/// Where the text of a stacked bar segment's centered data label (`ctr` or default) starts and
/// where its baseline lies: the text box of `insets` around `width` and `lines.single_line` is
/// centered horizontally and vertically on the segment's midpoint.
pub(super) fn centered_data_label_place(
    direction: BarDirection,
    (start, half): (Length, Length),
    value_mid: Length,
    (width, line_count): (Length, i64),
    (insets, lines): (Edges<Length>, LabelLines),
) -> Option<(Length, Length)> {
    let (mid_x, mid_y) = match direction {
        BarDirection::Up => (start + half, value_mid),
        BarDirection::Right => (value_mid, start - half),
    };
    let x_room = insets.left + width + insets.right;
    let y_room = insets.top + lines.single_line.checked_mul(line_count)? + insets.bottom;
    Some((
        mid_x - x_room.div_toward_zero(2) + insets.left,
        mid_y - y_room.div_toward_zero(2) + insets.top + lines.single_top,
    ))
}

/// Where the text of a bar's data label starts and where its baseline lies, for a bar that
/// runs in the direction `direction`, starts at `start` along the run and is twice `half`
/// thick, and that ends at `end` on the value axis, at or beyond the axis' crossing when
/// `beyond`: for a text `width` wide in a text box with the insets `insets` and of a face with
/// the lines `lines`.
///
/// For bars that run up, the box is centered on the bar. Above a bar at or above the axis'
/// crossing, the baseline lies [`CHART_DATA_LABEL_GAP`], the box's top inset and the face's win
/// descent above the bar's end; below a bar under it, the gap, the box's top inset and the
/// ascent of the face's single line below the bar's end. The bottom inset does not move a
/// label.
///
/// For bars that run right, right of a bar at or right of the axis' crossing, the text starts
/// the gap and the box's left inset beyond the bar's end; left of a bar below it, the text ends
/// the gap and the box's right inset before the bar's end. Up and down, the box of the insets
/// and the face's single line is centered on the bar.
pub(super) fn data_label_place(
    direction: BarDirection,
    (start, half): (Length, Length),
    (end, beyond): (Length, bool),
    (width, line_count): (Length, i64),
    (insets, lines): (Edges<Length>, LabelLines),
) -> Option<(Length, Length)> {
    let place = match direction {
        BarDirection::Up => {
            let room = insets.left + width + insets.right;
            let x = start + half - room.div_toward_zero(2) + insets.left;
            let extra = lines.single_line.checked_mul(line_count - 1)?;
            let baseline = if beyond {
                end - CHART_DATA_LABEL_GAP - insets.top - (lines.line - lines.top) - extra
            } else {
                end + CHART_DATA_LABEL_GAP + insets.top + lines.single_top
            };
            (x, baseline)
        }
        BarDirection::Right => {
            let x = if beyond {
                end + CHART_DATA_LABEL_GAP + insets.left
            } else {
                end - CHART_DATA_LABEL_GAP - insets.right - width
            };
            let room = insets.top + lines.single_line.checked_mul(line_count)? + insets.bottom;
            let middle = start - half;
            (
                x,
                middle - room.div_toward_zero(2) + insets.top + lines.single_top,
            )
        }
    };
    Some(place)
}

/// The legend key that a data label shows left of its text (`c:showLegendKey`): a square of the
/// legend key's side, [`CHART_LEGEND_KEY`] of the label's win line, with a lead of half the side
/// and [`CHART_LABEL_KEY_LEAD`] left of it and a gap of half the side and
/// [`CHART_LABEL_KEY_GAP`] between it and the text. The label's line of lead, key, gap and text
/// stands where the label of the text alone stands, and the key's middle lies half the win line
/// below the top of the label's first line. A label without a key has an empty key, of no width
/// and no paint.
#[derive(Clone, Copy)]
pub(super) struct LabelKey<'a> {
    /// The key's side.
    side: Length,
    /// The room left of the key.
    lead: Length,
    /// The room between the key and the text.
    gap: Length,
    /// What paints the key.
    fill: KeyFill<'a>,
}

impl<'a> LabelKey<'a> {
    /// The key of a label that shows none.
    const EMPTY: Self = Self {
        side: Length::ZERO,
        lead: Length::ZERO,
        gap: Length::ZERO,
        fill: KeyFill::None,
    };

    /// The key that the data label `labels` of the lines `lines` shows, painted by `fill`: the
    /// empty key when the label shows no legend key, and `None` when it shows one without a
    /// paint.
    pub(super) fn shown(
        labels: &DataLabelText,
        fill: Option<KeyFill<'a>>,
        lines: LabelLines,
    ) -> Option<Self> {
        if !labels.parts.legend_key.is_shown() {
            return Some(Self::EMPTY);
        }
        let side = lines.of_line(CHART_LEGEND_KEY)?;
        let half = side.div_toward_zero(2);
        Some(Self {
            side,
            lead: half + CHART_LABEL_KEY_LEAD,
            gap: half + CHART_LABEL_KEY_GAP,
            fill: fill?,
        })
    }

    /// The width that the key adds to its label's line: the lead, the side and the gap.
    pub(super) fn width(self) -> Length {
        self.lead + self.side + self.gap
    }

    /// Appends the key, painted against `theme`, of a label whose line starts at `left` and
    /// whose first baseline lies at `baseline`, in a face of the lines `lines`; a key without a
    /// paint appends nothing.
    fn push(
        self,
        items: &mut Vec<Item>,
        (left, baseline): (Length, Length),
        (lines, theme): (LabelLines, &ShapeTheme),
    ) -> Option<()> {
        if matches!(self.fill, KeyFill::None) {
            return Some(());
        }
        let middle = baseline - lines.single_top + lines.line.div_toward_zero(2);
        let top = middle - self.side.div_toward_zero(2);
        items.push(filled_key_item(
            self.fill,
            (left + self.lead, top),
            (self.side, self.side),
            theme,
        )?);
        Some(())
    }
}

/// A chart text shaped in one face ([`Layout::chart_text`]).
pub(super) struct ChartText {
    /// The face's font.
    pub(super) font: FontId,
    /// The size that the text is drawn at, on the device.
    pub(super) size: Length,
    /// Each glyph and the characters it draws: its own, and those of the parts of a ligature
    /// after it.
    pub(super) glyphs: Vec<(u32, String)>,
    /// Each glyph's advance at the size in the markup, with the blanks of a label format after
    /// it.
    pub(super) advances: Vec<Length>,
    /// The blank before the first glyph: the blanks of a label format before its text.
    pub(super) lead: Length,
    /// The blank after the last glyph: the blanks of a label format after its text, which a
    /// value label's room counts and a data label's width does not.
    trail: Length,
}

impl ChartText {
    /// The blank before the first glyph and the sum of the advances: the width by which a
    /// data label is placed, without its trail.
    pub(super) fn width(&self) -> Length {
        self.lead + self.advances.iter().copied().sum()
    }

    /// The width and the blank after the last glyph: the room by which a value label of an axis
    /// is placed.
    pub(super) fn room(&self) -> Length {
        self.width() + self.trail
    }

    /// The text without its glyphs and blanks, in its face and size: no width and nothing to
    /// draw.
    pub(super) fn without_glyphs(mut self) -> Self {
        self.glyphs.clear();
        self.advances.clear();
        self.lead = Length::ZERO;
        self.trail = Length::ZERO;
        self
    }

    /// Whether the text has no glyphs.
    pub(super) const fn is_empty(&self) -> bool {
        self.glyphs.is_empty()
    }

    /// The text with a blank `width` wide after its last glyph.
    fn with_blank_after(mut self, width: Length) -> Self {
        match self.advances.last_mut() {
            Some(last) => *last += width,
            None => self.lead += width,
        }
        self
    }

    /// The text followed by `next`, with `next`'s blank before it, or `None` when `next` is
    /// in another face.
    fn joined(self, next: Self) -> Option<Self> {
        if (self.font, self.size) != (next.font, next.size) {
            return None;
        }
        let mut joined = self.with_blank_after(next.lead);
        joined.glyphs.extend(next.glyphs);
        joined.advances.extend(next.advances);
        Some(joined)
    }

    /// The glyph run of the text with its blank before it at `x`, on the baseline `baseline`,
    /// in `color`.
    pub(super) fn item(self, mut x: Length, baseline: Length, color: Rgb) -> Option<Item> {
        x += self.lead;
        let mut shown = String::new();
        let mut glyphs = Vec::with_capacity(self.glyphs.len());
        for ((id, text), advance) in self.glyphs.into_iter().zip(self.advances) {
            let text_start = u32::try_from(shown.len()).ok()?;
            shown.push_str(&text);
            glyphs.push(Glyph {
                id,
                x,
                y: baseline,
                text_start,
                text_end: u32::try_from(shown.len()).ok()?,
            });
            x += advance;
        }
        Some(Item::Glyphs(GlyphRun {
            font: self.font,
            size: self.size,
            color,
            text: shown,
            glyphs,
            outline: None,
            filled: true,
            effect: false,
            turn: None,
        }))
    }
}

/// The run properties of the data labels `labels`: their font at their size, bold and italic as
/// their text says.
pub(super) fn data_label_props(labels: &DataLabelText) -> RunProps {
    RunProps {
        font_ascii: Some(labels.font.clone()),
        font_hansi: Some(labels.font.clone()),
        size: Some(labels.size),
        bold: labels.bold.then_some(true),
        italic: labels.italic.then_some(true),
        ..RunProps::default()
    }
}
