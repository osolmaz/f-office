//! The data labels of a drawn chart's bars where the target's quirk `ChartDataLabels` is
//! `OuterEnd`, and the labels of its axes where the target's quirk `ChartPlotArea` is
//! `FontLines`:
//! the value labels, whose width at the label size ends at one place before the plot area and
//! which stand at their values, and the category labels, each centered by that width in its
//! category width below the plot area. The glyphs of a label step by their advances at the
//! label size in the markup and are drawn at the size on the device.

use f_office_drawingml::color::{DrawColor, on_white};
use f_office_fonts::FontId;
use f_office_paint::{Glyph, GlyphRun, Item, Rgb};
use f_office_units::{Edges, Length};

use super::bars::{BarSpans, stacked_line_values};
use super::{Across, BarDirection, Clusters, LabelLines, ValueAxis, chart_props, marker_size};
use crate::chart::{
    Columns, DataLabelPosition, DataLabelText, Decimal, LabelFormat, LabelPiece, LineLook,
    SeriesLabels,
};
use crate::layout::Layout;
use crate::params::{CHART_DATA_LABEL_GAP, CHART_LINE_DATA_LABEL_MARKER_MIN};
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
        (axis, across): (&ValueAxis, Across<'_>),
        (plot, crossing, frame): (Edges<Length>, Length, Edges<Length>),
    ) -> (Vec<Item>, bool) {
        let (Some(lines), Some(value_lines)) = (self.label_lines(chart), self.value_lines(chart))
        else {
            return (Vec::new(), false);
        };
        let (mut items, mut all) = self.shown_value_labels(chart, axis, plot, value_lines);
        if chart.axis_forms.category_hidden {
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
    fn shown_value_labels(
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
        plot: Edges<Length>,
    ) -> Option<Vec<Item>> {
        let clusters = Clusters::of(chart, (gap, overlap), direction.run(plot))?;
        let spans = BarSpans::of(chart)?;
        let half = clusters.thickness.div_toward_zero(2);
        let mut items = Vec::new();
        for (index, one) in (0_i64..).zip(chart.bar_series()) {
            let SeriesLabels::Values(labels) = &one.labels else {
                continue;
            };
            let props = data_label_props(labels);
            let lines = self.lines_of(&props)?;
            let color = self.label_color(labels.fill.as_ref());
            for (category, value) in (0_i64..).zip(&one.values) {
                let Some(value) = *value else {
                    continue;
                };
                let start = direction.at(plot, clusters.start((category, index))?);
                let (text, own) = self.written_text(&props, (&labels.format, value))?;
                let (x, baseline) = bar_data_label_place(
                    (axis, direction, plot),
                    (start, half),
                    (&spans, index, category, value),
                    (labels.position, text.width()),
                    (labels.insets, lines),
                )?;
                items.push(text.item(x, baseline, own.unwrap_or(color))?);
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
        plot: Edges<Length>,
    ) -> Option<Vec<Item>> {
        let stacked = stacked_line_values(chart)?;
        let offset = chart.bar_series().len();
        let mut items = Vec::new();
        for (index, (one, look)) in chart.line_series().iter().zip(looks).enumerate() {
            let SeriesLabels::Values(labels) = &one.labels else {
                continue;
            };
            let props = data_label_props(labels);
            let lines = self.lines_of(&props)?;
            let color = self.label_color(labels.fill.as_ref());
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
                let (_, x) =
                    self.point_across(chart, Across::Bands, plot, (offset + index, category))?;
                let y = axis.along((plot.bottom, plot.top), place_value)?;
                let (text, own) = self.written_text(&props, (&labels.format, value))?;
                let (lx, baseline) = line_data_label_place(
                    (x, y),
                    (labels.position, clearance),
                    text.width(),
                    (labels.insets, lines),
                )?;
                items.push(text.item(lx, baseline, own.unwrap_or(color))?);
            }
        }
        Some(items)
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

/// Places one line point's data label relative to `(x, y)` at `position` (`Default` = `Right`).
fn line_data_label_place(
    (x, y): (Length, Length),
    (position, clearance): (DataLabelPosition, Length),
    width: Length,
    (insets, lines): (Edges<Length>, LabelLines),
) -> Option<(Length, Length)> {
    let x_room = insets.left + width + insets.right;
    let y_room = insets.top + lines.single_line + insets.bottom;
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
            y - clearance - insets.top - (lines.line - lines.top),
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
    (position, width): (DataLabelPosition, Length),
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
        DataLabelPosition::OutsideEnd => {
            data_label_place(direction, bar_run, (to_px, beyond), width, box_look)
        }
        DataLabelPosition::InsideEnd => {
            data_label_place(direction, bar_run, (to_px, !beyond), width, box_look)
        }
        DataLabelPosition::InsideBase => {
            data_label_place(direction, bar_run, (from_px, beyond), width, box_look)
        }
        DataLabelPosition::Center => {
            let value_mid = from_px + (to_px - from_px).div_toward_zero(2);
            centered_data_label_place(direction, bar_run, value_mid, width, box_look)
        }
        _ => return None,
    };
    Some(place)
}

/// Where the text of a stacked bar segment's centered data label (`ctr` or default) starts and
/// where its baseline lies: the text box of `insets` around `width` and `lines.single_line` is
/// centered horizontally and vertically on the segment's midpoint.
fn centered_data_label_place(
    direction: BarDirection,
    (start, half): (Length, Length),
    value_mid: Length,
    width: Length,
    (insets, lines): (Edges<Length>, LabelLines),
) -> (Length, Length) {
    let (mid_x, mid_y) = match direction {
        BarDirection::Up => (start + half, value_mid),
        BarDirection::Right => (value_mid, start - half),
    };
    let x_room = insets.left + width + insets.right;
    let y_room = insets.top + lines.single_line + insets.bottom;
    (
        mid_x - x_room.div_toward_zero(2) + insets.left,
        mid_y - y_room.div_toward_zero(2) + insets.top + lines.single_top,
    )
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
fn data_label_place(
    direction: BarDirection,
    (start, half): (Length, Length),
    (end, beyond): (Length, bool),
    width: Length,
    (insets, lines): (Edges<Length>, LabelLines),
) -> (Length, Length) {
    match direction {
        BarDirection::Up => {
            let room = insets.left + width + insets.right;
            let x = start + half - room.div_toward_zero(2) + insets.left;
            let baseline = if beyond {
                end - CHART_DATA_LABEL_GAP - insets.top - (lines.line - lines.top)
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
            let room = insets.top + lines.single_line + insets.bottom;
            let middle = start - half;
            (
                x,
                middle - room.div_toward_zero(2) + insets.top + lines.single_top,
            )
        }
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

/// The run properties of the data labels `labels`: their font at their size.
pub(super) fn data_label_props(labels: &DataLabelText) -> RunProps {
    RunProps {
        font_ascii: Some(labels.font.clone()),
        font_hansi: Some(labels.font.clone()),
        size: Some(labels.size),
        ..RunProps::default()
    }
}
