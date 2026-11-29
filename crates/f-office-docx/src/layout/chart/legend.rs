//! The legend of a drawn chart where the target's quirk `ChartPlotArea` is `FontLines`. The
//! legend stands in its area, the frame below the title's lines. Each entry is a key and the
//! series' name after it, in the legend's face: the chart's font, bold or italic as the legend's
//! names are. The key stands in the middle of its area: a square in its series' fill in an area
//! of two of its sides, or for a line chart a stroke in its series' line look, with its marker,
//! in an area of [`CHART_LINE_KEY_AREA`], or [`CHART_LINE_KEY_DASHED_AREA`] for dashed lines
//! ([`Keys`]). A legend at the right has one entry in each
//! row; a legend at the bottom or the top has its entries in one row, spaced by the room that
//! their names and key areas count for, up to a cap of the frame's width. A legend with a manual
//! layout stands in its box, in one row or one column, and leaves the plot area where it is
//! without the layout.

use f_office_drawingml::color::{DrawColor, on_white};
use f_office_drawingml::gradient::LinearGradient;
use f_office_drawingml::theme::ShapeTheme;
use f_office_paint::{Item, Point, Rect};
use f_office_units::scale::THOUSANDTHS;
use f_office_units::{Edges, Length};

use super::bars::{legend_order, reverses_line_legend};
use super::labels::ChartText;
use super::{
    Across, LabelLines, ValueAxis, layout_edges, legend_props, line_commands, line_width,
    marker_items, marker_size, path,
};
use crate::chart::{ChartGroup, Columns, LegendBox, LegendPlace, LineLook, Marker, SeriesFill};
use crate::layout::Layout;
use crate::params::{
    CHART_LEGEND_AREA_TITLE, CHART_LEGEND_BOX_COLUMN_KEY, CHART_LEGEND_BOX_ENTRY,
    CHART_LEGEND_BOX_ROW_KEY, CHART_LEGEND_ENTRY_FACTOR, CHART_LEGEND_ENTRY_SIDES,
    CHART_LEGEND_KEY, CHART_LEGEND_NAME_INSET, CHART_LEGEND_ROW_CAP, CHART_LEGEND_ROW_INSET,
    CHART_LEGEND_ROW_LEAD, CHART_LEGEND_ROW_LINES, CHART_LEGEND_ROW_PAD, CHART_LEGEND_SIDE_START,
    CHART_LINE_KEY_AREA, CHART_LINE_KEY_DASHED_AREA, CHART_LINE_KEY_MARKER_SHARE,
    CHART_LINE_KEY_STROKE, CHART_LINES_LEGEND_ROOM, CHART_LINES_SIDE_LEGEND,
    CHART_STYLE_LINE_STYLES,
};

/// The kind of the keys of a chart's legend, which decides the area of each entry's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Keys {
    /// A square in each entry's fill, in the middle of an area of two of its sides.
    Squares,
    /// A stroke in each series' line look, with the series' marker, in the middle of an area
    /// of this width: the keys of a line chart.
    Lines(Length),
}

impl Keys {
    /// The keys of the legend of `chart`: for a line, combination, or lined scatter chart, areas
    /// of [`CHART_LINE_KEY_AREA`], or of [`CHART_LINE_KEY_DASHED_AREA`] when a series' line has
    /// a dash; for a markers-alone scatter chart (all series without lines), square-sized areas
    /// holding each series' marker.
    pub(super) fn of(chart: &Columns) -> Self {
        match &chart.group {
            ChartGroup::Lines { looks, .. } | ChartGroup::Combo { looks, .. } => {
                Self::line_keys(looks)
            }
            ChartGroup::Scatter { looks, .. } => {
                if looks.iter().all(|look| look.width.is_none()) {
                    Self::Squares
                } else {
                    Self::line_keys(looks)
                }
            }
            ChartGroup::Columns { .. }
            | ChartGroup::Bars { .. }
            | ChartGroup::Pie { .. }
            | ChartGroup::Doughnut { .. } => Self::Squares,
        }
    }

    /// Line-key area width for `looks`: [`CHART_LINE_KEY_DASHED_AREA`] when any series is dashed,
    /// else [`CHART_LINE_KEY_AREA`].
    fn line_keys(looks: &[LineLook]) -> Self {
        Self::Lines(if looks.iter().any(|look| look.dash.is_some()) {
            CHART_LINE_KEY_DASHED_AREA
        } else {
            CHART_LINE_KEY_AREA
        })
    }

    /// How far an entry's name starts after the left edge that a square key of side `side`
    /// has in the entry: the square and the gap after it ([`name_gap`]), or, for a line key,
    /// its area less half the side and [`CHART_LEGEND_NAME_INSET`].
    fn lead(self, side: Length) -> Length {
        match self {
            Self::Squares => side + name_gap(side),
            Self::Lines(area) => area - side.div_toward_zero(2) - CHART_LEGEND_NAME_INSET,
        }
    }

    /// What an entry's key counts beside its name in a legend row whose square keys have the
    /// side `side`: [`CHART_LEGEND_ENTRY_SIDES`] sides, or a line key's area.
    fn row_room(self, side: Length) -> Option<Length> {
        match self {
            Self::Squares => side.checked_mul(CHART_LEGEND_ENTRY_SIDES),
            Self::Lines(area) => Some(area),
        }
    }

    /// What the keys add to the widest name in the room of a legend at the left or the right
    /// whose line is `lines`: [`CHART_LINES_SIDE_LEGEND`] of the line, two square sides with
    /// the gap and margins, or a line key's area.
    pub(super) fn side_room(self, lines: LabelLines) -> Option<Length> {
        match self {
            Self::Squares => lines.of_line(CHART_LINES_SIDE_LEGEND),
            Self::Lines(area) => Some(area),
        }
    }
}

impl Layout<'_> {
    /// Adds the chart's axis labels, its title, its axis titles and its legend to `items`, and
    /// says whether they are all of its text: a title or a legend that these rules do not draw
    /// is left out.
    pub(super) fn chart_texts(
        &mut self,
        chart: &Columns,
        (axis, secondary, across, plot, crossing): (
            &ValueAxis,
            Option<&ValueAxis>,
            Across<'_>,
            Edges<Length>,
            Length,
        ),
        (legend_plot, frame): (Edges<Length>, Edges<Length>),
        items: &mut Vec<Item>,
    ) -> bool {
        let (labels, all) =
            self.axis_labels(chart, (axis, secondary, across), (plot, crossing, frame));
        items.extend(labels);
        let title = chart.title.as_ref().map_or(Some(()), |title| {
            self.chart_title(title, frame)
                .map(|lines| items.extend(lines))
        });
        let axis_titles = self
            .axis_title_items(chart, (axis, plot), frame)
            .map(|titles| items.extend(titles));
        let legend = chart.legend.map_or(Some(()), |_| {
            self.chart_legend(chart, legend_plot, frame)
                .map(|legend| items.extend(legend))
        });
        all && title.is_some() && axis_titles.is_some() && legend.is_some()
    }

    /// The keys and names of the chart's legend, or `None` when these rules do not draw it: a
    /// legend at the left without a manual layout, one in another font than the labels', one
    /// with entries of its own ([`crate::chart::LegendText::own_entries`]), a series without a
    /// name, a row that goes on more than one line ([`row_keys`]), rows taller than the
    /// legend's area, a manual layout in another mode than the edge mode, or entries that its box
    /// does not hold in one row or one column ([`boxed_keys`]). The legend's
    /// lines are those of its face ([`Self::legend_lines`]). A square key has a side of
    /// [`CHART_LEGEND_KEY`] of the legend's line, and the places of the entries are the left
    /// edges and middles of such squares; a line key stands in its area there ([`Keys`]). Each
    /// name starts [`CHART_LEGEND_NAME_INSET`] before the end of its key's area, at the
    /// legend's size, with its baseline as far below the key's middle as a value label's lies
    /// below its value ([`LabelLines::value_baseline`]).
    pub(super) fn chart_legend(
        &mut self,
        chart: &Columns,
        plot: Edges<Length>,
        frame: Edges<Length>,
    ) -> Option<Vec<Item>> {
        if chart.legend_font != chart.font || chart.legend_text.own_entries {
            return None;
        }
        let place = chart.legend?;
        let lines = self.legend_lines(chart)?;
        let names = self.legend_names(chart)?;
        let side = lines.of_line(CHART_LEGEND_KEY)?;
        let kind = Keys::of(chart);
        let keys = match chart.legend_box {
            LegendBox::Automatic => {
                self.automatic_keys(chart, (place, &names), (kind, side, lines), (plot, frame))?
            }
            LegendBox::Manual(layout) => boxed_keys(
                &names,
                place,
                (kind, side, lines),
                layout_edges(frame, layout)?,
            )?,
            LegendBox::Other => return None,
        };
        self.legend_items(chart, names, &keys, (kind, side, lines))
    }

    /// The left edge and the middle of each key of a legend at `place` without a manual layout,
    /// whose names are `names`: at the right beside the plot area ([`side_keys`]), and at the
    /// bottom or the top in one row ([`row_keys`]) at the frame's bottom or the top of the
    /// legend's area ([`Self::legend_area_top`]). `None` at the left.
    fn automatic_keys(
        &mut self,
        chart: &Columns,
        (place, names): (LegendPlace, &[ChartText]),
        (kind, side, lines): (Keys, Length, LabelLines),
        (plot, frame): (Edges<Length>, Edges<Length>),
    ) -> Option<Vec<(Length, Length)>> {
        let area_top = self.legend_area_top(chart, frame)?;
        let row_middle = CHART_LEGEND_ROW_INSET + lines.line.div_toward_zero(2);
        let keys = (kind, side, lines);
        match place {
            LegendPlace::Right => {
                side_keys(names.len(), (side, lines), (area_top, frame.bottom), plot)
            }
            LegendPlace::Bottom => row_keys(names, keys, frame, frame.bottom - row_middle),
            LegendPlace::Top => row_keys(names, keys, frame, area_top + row_middle),
            LegendPlace::Left => None,
        }
    }

    /// The name of each entry ([`legend_entries`]), shaped in the legend's face at the labels'
    /// size, or `None` when one has no name.
    fn legend_names(&mut self, chart: &Columns) -> Option<Vec<ChartText>> {
        let props = legend_props(chart);
        legend_entries(chart)
            .into_iter()
            .map(|(name, _)| self.chart_text(&props, name?))
            .collect()
    }

    /// The top of the legend's area: the frame's top, below a title its lines
    /// ([`Self::title_line_count`]) and [`CHART_LEGEND_AREA_TITLE`].
    fn legend_area_top(&mut self, chart: &Columns, frame: Edges<Length>) -> Option<Length> {
        let Some(title) = &chart.title else {
            return Some(frame.top);
        };
        let lines = self.title_line_count(title, frame)?;
        let title_lines = self.chart_line(chart, title.size)?.checked_mul(lines)?;
        Some(frame.top + title_lines + CHART_LEGEND_AREA_TITLE)
    }

    /// Each entry's key at its place ([`legend_entries`]), with its name after it
    /// ([`Keys::lead`]): a square, a line chart's line key ([`Self::line_key`]), or a combination
    /// chart's wide bar key.
    fn legend_items(
        &self,
        chart: &Columns,
        names: Vec<ChartText>,
        keys: &[(Length, Length)],
        (kind, side, lines): (Keys, Length, LabelLines),
    ) -> Option<Vec<Item>> {
        let lead = kind.lead(side);
        let down = lines.value_baseline()?;
        let color = self.label_color(chart.legend_fill.as_ref());
        let mut items = Vec::with_capacity(keys.len() * 2);
        for (index, (((_, fill), name), &(left, middle))) in legend_entries(chart)
            .into_iter()
            .zip(names)
            .zip(keys)
            .enumerate()
        {
            self.push_legend_key(
                chart,
                (index, fill),
                (left, middle),
                (kind, side, lines.size),
                &mut items,
            )?;
            items.push(name.item(left + lead, middle + down, color)?);
        }
        Some(items)
    }

    /// Appends the swatch or line key for legend entry `index` at `(left, middle)`.
    fn push_legend_key(
        &self,
        chart: &Columns,
        (index, fill): (usize, KeyFill<'_>),
        (left, middle): (Length, Length),
        (kind, side, font_size): (Keys, Length, Length),
        items: &mut Vec<Item>,
    ) -> Option<()> {
        let theme = &self.shaper.theme().shapes;
        let top = middle - side.div_toward_zero(2);
        match kind {
            Keys::Squares => match &chart.group {
                ChartGroup::Scatter { looks, .. } => {
                    let look = looks.get(index)?;
                    let KeyFill::Color(fill) = fill else {
                        return None;
                    };
                    let center = Point {
                        x: left + side.div_toward_zero(2),
                        y: middle,
                    };
                    items.extend(self.line_key(look, fill, (side, font_size), center)?);
                }
                _ => {
                    items.push(filled_key_item(fill, (left, top), (side, side), theme)?);
                }
            },
            Keys::Lines(area) => {
                let center = left - side.div_toward_zero(2) + area.div_toward_zero(2);
                match line_key_entry(chart, index)? {
                    KeyEntry::Line(look) => {
                        let KeyFill::Color(fill) = fill else {
                            return None;
                        };
                        items.extend(self.line_key(
                            look,
                            fill,
                            (area, font_size),
                            Point {
                                x: center,
                                y: middle,
                            },
                        )?);
                    }
                    KeyEntry::WideBar => {
                        let width = Length::from_units(
                            area.units()
                                .checked_mul(CHART_LINE_KEY_STROKE.units())?
                                .checked_div(CHART_LINE_KEY_AREA.units())?,
                        );
                        items.push(filled_key_item(
                            fill,
                            (center - width.div_toward_zero(2), top),
                            (width, side),
                            theme,
                        )?);
                    }
                }
            }
        }
        Some(())
    }

    /// The items of a line key whose middle is `center`, in an area `area` wide of a legend
    /// whose text is `size`: a horizontal stroke in the line look `look` of the series whose
    /// fill is `fill` (its width, round caps and dash), as long as [`CHART_LINE_KEY_STROKE`] is
    /// of [`CHART_LINE_KEY_AREA`], none for a series without a line, then the series' marker at
    /// the middle, at its size up to [`CHART_LINE_KEY_MARKER_SHARE`] of `size`'s whole points,
    /// cut to a whole point ([`key_marker_cap`]). No items when
    /// the theme gives the line no width, as the series has no line then; `None` when the dashes
    /// are too many ([`line_commands`]).
    fn line_key(
        &self,
        look: &LineLook,
        fill: &DrawColor,
        (area, size): (Length, Length),
        center: Point,
    ) -> Option<Vec<Item>> {
        let theme = &self.shaper.theme().shapes;
        let Some((rgb, alpha)) = fill.resolve(&theme.colors) else {
            return Some(Vec::new());
        };
        let color = on_white(rgb, alpha);
        let width = match look
            .width
            .map(|width| line_width(width, theme, CHART_STYLE_LINE_STYLES))
        {
            Some(None) => return Some(Vec::new()),
            width => width.flatten(),
        };
        let mut items = Vec::new();
        if let Some(width) = width {
            let stroke = area
                .units()
                .checked_mul(CHART_LINE_KEY_STROKE.units())?
                .checked_div(CHART_LINE_KEY_AREA.units())?;
            let half = Length::from_units(stroke).div_toward_zero(2);
            let ends = [
                Point {
                    x: center.x - half,
                    y: center.y,
                },
                Point {
                    x: center.x + half,
                    y: center.y,
                },
            ];
            items.push(path(line_commands(&ends, width, look.dash)?, color));
        }
        let size_cap = key_marker_cap(size)?;
        if let Some(marker) = &look.marker
            && let Some(own) = marker_size(marker, theme)
        {
            let key_marker = Marker {
                size: Some(own.min(size_cap)),
                ..marker.clone()
            };
            items.extend(marker_items(
                &key_marker,
                center,
                (fill, color),
                theme,
                &self.device,
            ));
        }
        Some(items)
    }
}

/// What a line-area legend entry draws: a line stroke (with optional marker), or a wide bar
/// rectangle in a combination chart.
enum KeyEntry<'a> {
    /// A line series key.
    Line(&'a LineLook),
    /// A bar series key in a combination chart.
    WideBar,
}

/// Resolves the key entry at legend position `index` for a line, scatter, or combination chart.
fn line_key_entry(chart: &Columns, index: usize) -> Option<KeyEntry<'_>> {
    match &chart.group {
        ChartGroup::Lines { looks, .. } => {
            let slot = if reverses_line_legend(chart) {
                looks.len().checked_sub(1 + index)?
            } else {
                index
            };
            looks.get(slot).map(KeyEntry::Line)
        }
        ChartGroup::Scatter { looks, .. } => looks.get(index).map(KeyEntry::Line),
        ChartGroup::Combo {
            bar_count, looks, ..
        } => {
            if index < *bar_count {
                Some(KeyEntry::WideBar)
            } else {
                looks.get(index - *bar_count).map(KeyEntry::Line)
            }
        }
        _ => None,
    }
}

/// A filled rectangle or gradient legend key of `(width, height)` at `(x, y)`.
fn filled_key_item(
    fill: KeyFill<'_>,
    (x, y): (Length, Length),
    (width, height): (Length, Length),
    theme: &ShapeTheme,
) -> Option<Item> {
    match fill {
        KeyFill::Color(fill) => {
            let (rgb, alpha) = fill.resolve(&theme.colors)?;
            Some(Item::Rect(Rect {
                x,
                y,
                width,
                height,
                color: on_white(rgb, alpha),
            }))
        }
        KeyFill::Gradient(gradient) => {
            let corners = (
                Point { x, y },
                Point {
                    x: x + width,
                    y: y + height,
                },
            );
            Some(Item::Gradient(gradient.item(corners, &theme.colors)?))
        }
    }
}

/// The largest marker at a line key's middle in a legend whose text is `size`:
/// [`CHART_LINE_KEY_MARKER_SHARE`] of the size cut to a whole point, cut to a whole point.
fn key_marker_cap(size: Length) -> Option<Length> {
    let point = Length::from_points(1)?.units();
    let share = size
        .units()
        .checked_div(point)?
        .checked_mul(point)?
        .checked_mul(CHART_LINE_KEY_MARKER_SHARE)?
        .checked_div(THOUSANDTHS)?;
    Some(Length::from_units(
        share.checked_div(point)?.checked_mul(point)?,
    ))
}

/// What paints the key of a legend entry: a color, or the gradient of a bar series.
#[derive(Clone, Copy)]
pub(super) enum KeyFill<'a> {
    /// A pie slice's fill, or a series' color.
    Color(&'a DrawColor),
    /// A bar series' gradient, over the key's own box.
    Gradient(&'a LinearGradient),
}

impl<'a> KeyFill<'a> {
    /// The legend key paint for a series fill, or `None` when per-point fills have none.
    fn of(fill: &'a SeriesFill) -> Option<Self> {
        match fill {
            SeriesFill::Color(color) => Some(Self::Color(color)),
            SeriesFill::Gradient(gradient) => Some(Self::Gradient(gradient)),
            SeriesFill::Points(colors) => colors.first().map(Self::Color),
        }
    }
}

/// The per-category legend fills when the legend names categories rather than series: a pie's
/// slice fills, a doughnut's first-ring slice fills, or a single-series bar/column chart whose
/// bars vary color by category.
fn category_legend_fills(chart: &Columns) -> Option<&[DrawColor]> {
    match &chart.group {
        ChartGroup::Pie { fills, .. } => return Some(fills),
        ChartGroup::Doughnut { .. } => {
            return chart.series.first().and_then(|series| match &series.fill {
                SeriesFill::Points(fills) => Some(fills.as_slice()),
                SeriesFill::Color(_) | SeriesFill::Gradient(_) => None,
            });
        }
        ChartGroup::Columns { .. }
        | ChartGroup::Bars { .. }
        | ChartGroup::Lines { .. }
        | ChartGroup::Scatter { .. }
        | ChartGroup::Combo { .. } => {}
    }
    match chart.series.as_slice() {
        [one] => match &one.fill {
            SeriesFill::Points(fills) => Some(fills),
            SeriesFill::Color(_) | SeriesFill::Gradient(_) => None,
        },
        _ => None,
    }
}

/// The name and the fill of each entry of the chart's legend, in its order: a pie's points or
/// a varied single-series bar chart's categories, named by their categories in their fills, and
/// every other chart's series in the legend's order ([`legend_order`]).
pub(super) fn legend_entries(chart: &Columns) -> Vec<(Option<&str>, KeyFill<'_>)> {
    if let Some(fills) = category_legend_fills(chart) {
        let names = chart.category_names.as_deref().unwrap_or_default();
        return (0..fills.len())
            .zip(fills)
            .map(|(index, fill)| (names.get(index).map(String::as_str), KeyFill::Color(fill)))
            .collect();
    }
    legend_order(chart)
        .into_iter()
        .filter_map(|series| Some((series.name.as_deref(), KeyFill::of(&series.fill)?)))
        .collect()
}

/// The left edge and the middle of each key of a legend at the right with `rows` entries in the
/// area from `top` to `bottom`: the keys start [`CHART_LEGEND_SIDE_START`] and half a key's side
/// right of the plot area, the rows step by [`CHART_LEGEND_ROW_PAD`] and
/// [`CHART_LINES_LEGEND_ROOM`] of the line, and their middle is the area's middle. `None` when
/// the rows are taller than the area.
fn side_keys(
    rows: usize,
    (side, lines): (Length, LabelLines),
    (top, bottom): (Length, Length),
    plot: Edges<Length>,
) -> Option<Vec<(Length, Length)>> {
    let step = row_step(lines)?;
    let rows = i64::try_from(rows).ok()?;
    let span = step.checked_mul(rows - 1)?;
    let height = bottom - top;
    if span + side > height {
        return None;
    }
    let first = top + (height - span).div_toward_zero(2);
    let left = plot.right + CHART_LEGEND_SIDE_START + side.div_toward_zero(2);
    (0..rows)
        .map(|row| Some((left, first + step.checked_mul(row)?)))
        .collect()
}

/// The step from one row of a legend at the right to the next: [`CHART_LEGEND_ROW_PAD`] and
/// [`CHART_LINES_LEGEND_ROOM`] of the line.
fn row_step(lines: LabelLines) -> Option<Length> {
    Some(CHART_LEGEND_ROW_PAD + lines.of_line(CHART_LINES_LEGEND_ROOM)?)
}

/// The left edge and the middle of each key of a legend at `place` whose names are `names`, in
/// the box `edges` of its manual layout. Each entry counts its drawn width (from its key to its
/// name's end, [`Keys::lead`]) and [`CHART_LEGEND_BOX_ENTRY`]. When the counted widths fit in the box, the entries take one
/// row ([`boxed_row`]); else, when two counted widths of the widest entry do not fit, one
/// column ([`boxed_column`]). `None` for entries that need more columns, whose places these
/// rules do not know, and for rows lower than the step of a legend at the right
/// ([`row_step`]), where the application may leave entries out.
fn boxed_keys(
    names: &[ChartText],
    place: LegendPlace,
    (kind, side, lines): (Keys, Length, LabelLines),
    edges: Edges<Length>,
) -> Option<Vec<(Length, Length)>> {
    let drawn: Vec<Length> = names
        .iter()
        .map(|name| kind.lead(side) + name.width())
        .collect();
    let counted = drawn.iter().fold(Length::ZERO, |sum, &width| {
        sum + width + CHART_LEGEND_BOX_ENTRY
    });
    let step = row_step(lines)?;
    if counted <= edges.right - edges.left {
        return boxed_row((&drawn, side), edges, counted, step);
    }
    boxed_column((&drawn, side), place, edges, step)
}

/// A quarter of a key's side `side`.
fn quarter(side: Length) -> Length {
    side.div_toward_zero(2).div_toward_zero(2)
}

/// The keys of entries whose drawn widths are `drawn` and whose counted widths add up to
/// `counted`, in one row in the box `edges`: the space that the counted widths leave in the
/// box stands in equal parts before, between and after them, each key stands a quarter of its
/// side and [`CHART_LEGEND_BOX_ROW_KEY`] into its counted width, and the keys' middle is the
/// box's middle. `None` when the box is lower than `step`.
fn boxed_row(
    (drawn, side): (&[Length], Length),
    edges: Edges<Length>,
    counted: Length,
    step: Length,
) -> Option<Vec<(Length, Length)>> {
    let height = edges.bottom - edges.top;
    if height < step {
        return None;
    }
    let count = i64::try_from(drawn.len()).ok()?;
    let space = (edges.right - edges.left - counted).div_toward_zero(count + 1);
    let middle = edges.top + height.div_toward_zero(2);
    let mut left = edges.left + space;
    let mut keys = Vec::with_capacity(drawn.len());
    for &width in drawn {
        keys.push((left + quarter(side) + CHART_LEGEND_BOX_ROW_KEY, middle));
        left = left + width + CHART_LEGEND_BOX_ENTRY + space;
    }
    Some(keys)
}

/// The keys of entries whose drawn widths are `drawn` and whose keys' side is `side` in one
/// column in the box `edges` of a legend at `place`: each entry's row is an equal part of the
/// box's height, with its key's middle at the row's middle. At the top or the bottom, the widest
/// counted width ([`CHART_LEGEND_BOX_ENTRY`]) less half a key's side is centered in the box and
/// the keys stand [`CHART_LEGEND_BOX_ROW_KEY`] into it, as in one row; at the left or the
/// right, the widest drawn width less half a key's side is centered and the keys stand
/// [`CHART_LEGEND_BOX_COLUMN_KEY`] from its left edge. `None`
/// when two counted widths of the widest entry fit in the box, where the entries take more
/// columns, when the widest entry is wider than the box, or when a row is lower than `step`.
fn boxed_column(
    (drawn, side): (&[Length], Length),
    place: LegendPlace,
    edges: Edges<Length>,
    step: Length,
) -> Option<Vec<(Length, Length)>> {
    let width = edges.right - edges.left;
    let widest = drawn.iter().copied().max()?;
    let column = widest + CHART_LEGEND_BOX_ENTRY;
    let count = i64::try_from(drawn.len()).ok()?;
    let row = (edges.bottom - edges.top).div_toward_zero(count);
    if column.checked_mul(2)? <= width || widest > width || row < step {
        return None;
    }
    let (centered, key) = match place {
        LegendPlace::Top | LegendPlace::Bottom => (column, CHART_LEGEND_BOX_ROW_KEY),
        LegendPlace::Left | LegendPlace::Right => (widest, CHART_LEGEND_BOX_COLUMN_KEY),
    };
    let left = edges.left + (width - centered + side.div_toward_zero(2)).div_toward_zero(2) + key;
    let middle = edges.top + row.div_toward_zero(2);
    (0..count)
        .map(|index| Some((left, middle + row.checked_mul(index)?)))
        .collect()
}

/// The gap from a key of `side` to its name: half the side less [`CHART_LEGEND_NAME_INSET`].
fn name_gap(side: Length) -> Length {
    side.div_toward_zero(2) - CHART_LEGEND_NAME_INSET
}

/// The left edge and the middle of each key of a legend row whose names are `names` and whose
/// keys' middle is `middle`. Each entry counts [`CHART_LEGEND_ENTRY_FACTOR`] of its name's
/// advances and of what its key counts ([`Keys::row_room`]: [`CHART_LEGEND_ENTRY_SIDES`] square
/// sides, or a line key's area), the entries count at most [`CHART_LEGEND_ROW_CAP`] of the
/// frame's width, and the row adds [`CHART_LEGEND_ROW_LINES`] of the line; what this leaves
/// beyond the drawn entries (from the key to the name's end, [`Keys::lead`]) is shared by equal
/// spaces before, between and after the entries. The row's extent, from
/// [`CHART_LEGEND_ROW_LEAD`] and half a square key's side before the first key's place to the
/// last name's end, is centered on the frame. `None` when the names' advances and what each
/// key counts pass the cap, where Word puts the entries on more than one line, or when the row
/// is wider than the frame.
fn row_keys(
    names: &[ChartText],
    (kind, side, lines): (Keys, Length, LabelLines),
    frame: Edges<Length>,
    middle: Length,
) -> Option<Vec<(Length, Length)>> {
    let count = i64::try_from(names.len()).ok()?;
    let drawn: Vec<Length> = names
        .iter()
        .map(|name| kind.lead(side) + name.width())
        .collect();
    let room = frame.right - frame.left;
    let cap = room
        .checked_mul(CHART_LEGEND_ROW_CAP)?
        .div_toward_zero(THOUSANDTHS);
    let (mut entries, mut names_and_sides) = (Length::ZERO, Length::ZERO);
    for name in names {
        let entry = name.width() + kind.row_room(side)?;
        names_and_sides += entry;
        entries += entry
            .checked_mul(CHART_LEGEND_ENTRY_FACTOR)?
            .div_toward_zero(THOUSANDTHS);
    }
    if names_and_sides > cap {
        return None;
    }
    let counted = entries.min(cap) + lines.of_line(CHART_LEGEND_ROW_LINES)?;
    let drawn_sum = drawn.iter().fold(Length::ZERO, |sum, &width| sum + width);
    let space = (counted - drawn_sum).div_toward_zero(count + 1);
    let extent = drawn_sum + space.checked_mul(count - 1)?;
    let lead = side.div_toward_zero(2) + CHART_LEGEND_ROW_LEAD;
    if extent + lead > room {
        return None;
    }
    let mut left = frame.left + (room - extent - lead).div_toward_zero(2) + lead;
    let mut keys = Vec::with_capacity(drawn.len());
    for width in drawn {
        keys.push((left, middle));
        left = left + width + space;
    }
    Some(keys)
}
