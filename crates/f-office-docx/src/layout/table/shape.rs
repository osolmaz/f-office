//! The table after the cascade: its grid lines, the regions and styles of its cells, and
//! their margins and borders.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::num::NonZeroUsize;

use f_office_units::{Length, div_round_i128};

use super::borders::SideLines;
use super::{Gaps, MergeAbove, Sides, Slot, Span, TopPart, band, heavier, line_room, width};
use crate::layout::Column;
use crate::layout::decisions::TableRules;
use crate::mode::ModeRules;
use crate::props::{Border, Color};
use crate::styles::TableStyle;
use crate::table::{
    Cell, Look, Merge, PreferredWidth, Region, Side, Table, TableAlignment, TableBorders,
    TableProps,
};

/// Where a row stands at a page break. A row that starts a page, below no row of its table,
/// takes the line of the table's top edge; a row below the header rows that repeat at the top
/// of a page meets the last of them; and a row that ends a page, above the next row of its
/// table, takes the line of its bottom edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PageEdges {
    /// What of its table stands above the row on its page.
    pub(super) above: Above,
    /// Whether the row ends a page above the next row of its table.
    pub(super) foot: bool,
}

/// What of its table stands above a row on its page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Above {
    /// The row before it in the table.
    #[default]
    Row,
    /// No row: the row starts a page.
    Nothing,
    /// The header rows that repeat at the top of the page, of which the row meets the last as
    /// it meets the row before it on one page, with the room that the line drawn there gets.
    Headers(HeaderRoom),
}

/// The room of the row below the header rows that repeat at the top of a page, where the line
/// drawn above it is the wider of its own top line and the last header row's bottom line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum HeaderRoom {
    /// The room of that drawn line, as below the row before it on one page.
    Line,
    /// The room of the line between it and the row before it in the table, which stands at
    /// the foot of the page before.
    RowBefore,
}

/// A table after the cascade, with the x of its grid lines: the cells of each row with their
/// grid lines, margins and borders, which it builds each time that it is asked, since it keeps
/// no slots.
pub(super) struct TableGrid<'t> {
    pub(super) table: &'t Table,
    pub(super) props: TableProps,
    pub(super) style: TableStyle,
    pub(super) lines: Vec<Length>,
    /// The number of grid columns.
    pub(super) columns: usize,
    /// The number of rows at the top that repeat on each page.
    pub(super) headers: usize,
    /// For a left-aligned table, how far the left edge of the text column lies right of the
    /// device grid: Word draws the lines inside the table from the column edge rounded to the
    /// grid, a half up or down as the target's quirk `TableLines` says. For a centered table
    /// under `CenteredTableLines::FromOuterEdge`, how far the outer edge of its left border
    /// lies right of its rounded dot, and under `CenteredTableLinesBefore15::FromColumnEdge`,
    /// how far the left edge of the text column lies right of its rounded dot. Any other table
    /// has none.
    pub(super) rounding: Option<Length>,
    /// For a left-aligned table whose cells run from left to right, or a centered one that
    /// takes a rounding from its outer edge, what the shift of its grid right of its indent or
    /// outer edge gains when it is rounded up to whole twips; for a centered one that takes a
    /// rounding from the column edge, the half twip that the half of an odd free width loses
    /// when it is rounded down to whole twips, as a length of zero or less. A target whose
    /// table lines are centered on their grid lines, rounded to the device, centers them that
    /// much further right (`TableLines::RoundsCenters`).
    pub(super) twip_rest: Length,
    /// For a centered table that takes a rounding from the column edge, that edge's dot: a
    /// line whose center lies left of it on exactly half a dot takes the dot below. A center
    /// on exactly half a dot takes the dot above in every other case.
    pub(super) halves_away_from: Option<Length>,
    /// For a centered table before mode 15 under `CenteredTableTextBefore15::WholeTwip`, whose
    /// cells run from left to right, the half twip that its place loses when the half of an
    /// odd free width is rounded down to whole twips, as a length of zero or less; for a
    /// left-aligned or centered table from mode 15 under `EdgeTableText::WholeTwipBorder`, what
    /// half its left border gains when it is rounded up to whole twips. The upright text of its
    /// cells starts that much further right. Any other table has none.
    pub(super) text_rest: Length,
    /// For a centered table from mode 15 whose cells run from left to right, under
    /// `CenteredTablePlace::FixedPointHalf`, the outer edge of its left border in fixed-point
    /// points, from which its lines and the text edges of its cells take their dots. Any other
    /// table has none.
    pub(super) outer_place: Option<crate::grid::FixedPlace>,
    /// What the shape takes from the target: how the first cell sets the grid, the columns of a
    /// table with cell spacing, the room of the line between two rows, what a merged cell takes
    /// over its rows, and the borders of the outer cells and of the style regions.
    table_rules: TableRules,
    /// The layout device, which draws the cells' side lines.
    device: crate::grid::Device,
    /// The cells of each row with the grid columns that they cover.
    spans: Vec<Vec<Span<'t>>>,
}

/// A table after the cascade with its grid lines ([`TableGrid`]), which keeps the slots of each
/// row between two rows of the table on one page, each row's built once, when it is first
/// asked for. It is made from the finished grid, so that no slot is asked for before the grid
/// lines are set.
pub(super) struct Shape<'t> {
    /// The table with its grid lines.
    pub(super) grid: TableGrid<'t>,
    /// The kept slots, one cell for each row of the table.
    slots: Vec<OnceCell<Vec<Slot<'t>>>>,
    /// `column.left` of the column this shape's grid lines currently sit in.
    column_left: Length,
    /// Whether the table follows `self.column` across column/page breaks (inline body table).
    follows_column: bool,
}

/// The cells of a row with the grid columns that they cover.
/// The half twip that a centered table's first grid line `start` loses when it is put on a
/// whole twip past the left edge `left` of its text column: zero for an even free width, minus
/// half a twip for an odd one, the half dropped toward the left.
fn half_twip_rest(start: Length, left: Length) -> Length {
    Length::from_units(-(start - left).units().rem_euclid(Length::UNITS_PER_TWIP))
}

/// The space of a border side of `none` that names one ([`Side::Spaced`]), else zero.
fn side_space(side: Option<Side>) -> Length {
    match side {
        Some(Side::Spaced(space)) => space,
        _ => Length::ZERO,
    }
}

fn row_spans(row: &crate::table::Row) -> Vec<Span<'_>> {
    let mut end = row.grid_before;
    row.cells
        .iter()
        .map(|cell| {
            let first = end;
            end += cell.span.get();
            Span { cell, first, end }
        })
        .collect()
}

/// What a table's shape takes from the layout.
#[derive(Clone, Copy)]
pub(super) struct Context {
    /// The rules of the compatibility mode.
    pub(super) rules: ModeRules,
    /// The layout device.
    pub(super) device: crate::grid::Device,
    /// What the shape takes from the target: how the first cell sets the grid, the columns of a
    /// table with cell spacing, the room of the line between two rows, what a merged cell takes
    /// over its rows, and the borders of the outer cells and of the style regions.
    pub(super) table_rules: TableRules,
    /// Whether the section runs from right to left (`w:bidi`).
    pub(super) right_to_left: bool,
}

/// Whether the saved grid of `table` disagrees with the widths of its cells ([`cell_widths`]).
pub(super) fn cells_disagree(table: &Table) -> bool {
    !table.grid.is_empty()
        && cell_widths(table, table.grid.len()).is_some_and(|cells| cells != table.grid)
}

/// The share `part / whole` of `length`, to the nearest unit of the display list. `None` when
/// `whole` is not above zero or the share does not fit.
fn share(length: Length, part: Length, whole: Length) -> Option<Length> {
    if whole <= Length::ZERO {
        return None;
    }
    let units = div_round_i128(
        i128::from(length.units()) * i128::from(part.units()),
        i128::from(whole.units()),
    );
    i64::try_from(units).ok().map(Length::from_units)
}

/// The widths that the cells of `table` give its `columns` grid columns: for each, the widest
/// width in twips of a cell of one column that starts there in any row. `None` when a column has
/// no such cell.
fn cell_widths(table: &Table, columns: usize) -> Option<Vec<Length>> {
    (0..columns)
        .map(|column| widest_cell_width(table, column))
        .collect()
}

/// The widest width in twips above zero of a cell of one column of `table` that starts at the
/// grid column `column`, in any row, or none.
fn widest_cell_width(table: &Table, column: usize) -> Option<Length> {
    table
        .rows
        .iter()
        .filter_map(|row| {
            let mut start = row.grid_before;
            row.cells.iter().find_map(|cell| {
                let here = start;
                start += cell.span.get();
                cell.width.and_then(PreferredWidth::length).filter(|width| {
                    here == column && cell.span == NonZeroUsize::MIN && *width > Length::ZERO
                })
            })
        })
        .max()
}

impl<'t> Shape<'t> {
    /// The shape of `table` in `column`, with the grid lines of [`TableGrid::new`] and a cell
    /// of kept slots for each row.
    pub(super) fn new(
        table: &'t Table,
        style: TableStyle,
        column: &Column,
        context: &Context,
        least: &[Vec<Length>],
    ) -> Self {
        Self {
            grid: TableGrid::new(table, style, column, *context, least),
            slots: table.rows.iter().map(|_| OnceCell::new()).collect(),
            column_left: column.left,
            follows_column: table.props.placement.is_none() && column.cell.is_none(),
        }
    }

    /// Whether this table follows the body's column across column and page breaks.
    pub(super) const fn follows_column(&self) -> bool {
        self.follows_column
    }

    /// Realigns an inline body table's grid lines and cached slots to `column` after moving to a
    /// new column or mirrored page. Returns the horizontal shift of the table's left edge.
    pub(super) fn realign_to(&mut self, column: &Column, context: &Context) -> Length {
        if !self.follows_column || column.left == self.column_left {
            return Length::ZERO;
        }
        let old_left = self.grid.left_edge();
        let widths = self.grid.column_widths_drawn();
        let rules = context.rules.for_table(column.cell.is_some());
        self.grid.place_in(column, &widths, rules, *context);
        for cell in &mut self.slots {
            cell.take();
        }
        self.column_left = column.left;
        self.grid.left_edge() - old_left
    }

    /// The cells of a row with their grid lines, margins and borders, between two rows of the
    /// table on one page.
    pub(super) fn slots(&self, row: usize) -> &[Slot<'t>] {
        self.slots.get(row).map_or(&[], |slots| {
            slots.get_or_init(|| self.grid.build_slots(row, PageEdges::default()))
        })
    }

    /// The cells of a row with their grid lines, margins and borders, where the row stands at
    /// the page's edges `edges`: the kept slots between two rows on one page, and slots built
    /// for the row at a page's top or foot.
    pub(super) fn slots_at(&self, row: usize, edges: PageEdges) -> Cow<'_, [Slot<'t>]> {
        if edges == PageEdges::default() {
            Cow::Borrowed(self.slots(row))
        } else {
            Cow::Owned(self.grid.build_slots(row, edges))
        }
    }

    /// The cells of row `row` for its part that meets `above` on its page: in a table with
    /// cell spacing whose own outline opens each page's part (`TableGrid::page_part_lines`),
    /// with the room of the line that opens a part at a page's top; else the row's cells.
    pub(super) fn part_slots(&self, row: usize, above: Above) -> Cow<'_, [Slot<'t>]> {
        if self.grid.page_part_lines(row).is_some() {
            self.slots_at(row, PageEdges { above, foot: false })
        } else {
            Cow::Borrowed(self.slots(row))
        }
    }

    /// The room of the border below a row.
    pub(super) fn bottom_border(&self, row: usize) -> Length {
        // With cell spacing, a row holds its cells' bottom lines and the spacing below them,
        // and the table's bottom line follows the spacing again below the last row.
        if let Some(spacing) = self.grid.spacing() {
            return spacing + width(self.grid.outline(row).bottom);
        }
        self.slots(row)
            .iter()
            .map(|slot| slot.bottom_room)
            .max()
            .unwrap_or(Length::ZERO)
    }

    /// The room of the line below a row that ends a page: the line of the row's outer edge,
    /// the cell's own bottom line or the table's, as below the table's last row.
    pub(super) fn foot_border(&self, row: usize) -> Length {
        if self.grid.spacing().is_some() {
            // Below a row other than the table's last, a part of the table that the page's
            // foot ends takes the line that closes it there, where the target draws one.
            let last = row + 1 >= self.grid.table.rows.len();
            return match self.grid.page_part_lines(row) {
                Some((_, foot)) if !last => width(foot),
                _ => self.bottom_border(row),
            };
        }
        let foot = PageEdges {
            foot: true,
            ..PageEdges::default()
        };
        self.slots_at(row, foot)
            .iter()
            .map(|slot| slot.bottom_room)
            .max()
            .unwrap_or(Length::ZERO)
    }

    /// The room below the content of a row that splits at a page's foot: the border below the
    /// row, and in a table with cell spacing whose page parts the target closes as tables of
    /// their own, the cells' bottom lines with the spacing below them and the line that closes
    /// the part there (`TableGrid::page_part_lines`).
    pub(super) fn split_foot_room(&self, row: usize) -> Length {
        match self.grid.page_part_lines(row) {
            Some((_, foot)) => Self::bottoms(self.slots(row)) + width(foot),
            None => self.bottom_border(row),
        }
    }

    /// What a row of a table with cell spacing holds below its cells' content: the largest of
    /// its cells' bottom lines with the spacing below them. Zero without cell spacing.
    pub(super) fn bottoms(slots: &[Slot]) -> Length {
        slots
            .iter()
            .filter_map(|slot| Some(slot.gaps?.bottom + width(slot.borders.bottom)))
            .max()
            .unwrap_or(Length::ZERO)
    }

    /// The part of a row above the content of its cells: the largest room of the cells' top
    /// borders, and with cell spacing the gap above the cells' boxes too.
    pub(super) fn top_part(slots: &[Slot]) -> Length {
        slots
            .iter()
            .map(|slot| slot.gaps.map_or(Length::ZERO, |gaps| gaps.top) + slot.top_room)
            .max()
            .unwrap_or(Length::ZERO)
    }
}

impl<'t> TableGrid<'t> {
    /// The widths of the grid columns between the grid lines, from the leading edge: of a
    /// right-to-left table, from its right edge.
    pub(super) fn column_widths_drawn(&self) -> Vec<Length> {
        self.lines
            .windows(2)
            .filter_map(|pair| match pair {
                [a, b] => Some(if b >= a { *b - *a } else { *a - *b }),
                _ => None,
            })
            .collect()
    }

    /// The table after the cascade in `column`, with its grid lines.
    pub(super) fn new(
        table: &'t Table,
        style: TableStyle,
        column: &Column,
        Context {
            rules,
            device,
            table_rules,
            right_to_left,
        }: Context,
        least: &[Vec<Length>],
    ) -> Self {
        let mut props = style.table.clone();
        props.apply(&table.props);
        let mut grid = Self {
            table,
            props,
            style,
            lines: Vec::new(),
            columns: 0,
            headers: table.rows.iter().take_while(|row| row.header).count(),
            rounding: None,
            twip_rest: Length::ZERO,
            halves_away_from: None,
            text_rest: Length::ZERO,
            outer_place: None,
            table_rules,
            device,
            spans: table.rows.iter().map(row_spans).collect(),
        };
        // A nested table takes the rule from mode 15 in every mode.
        let rules = rules.for_table(column.cell.is_some());
        let widths = grid.column_widths(column.width, rules);
        let widths = table_rules
            .fitting_cells(|| grid.fitting_cells(&widths, column, rules, least))
            .or_else(|| table_rules.wide_grid(|| grid.wide_grid(&widths, column, rules, least)))
            .unwrap_or(widths);
        grid.place_in(
            column,
            &widths,
            rules,
            Context {
                rules,
                device,
                table_rules,
                right_to_left,
            },
        );
        grid
    }

    /// Places the grid lines and device-rounding state of `self` for `widths` inside `column`.
    fn place_in(
        &mut self,
        column: &Column,
        widths: &[Length],
        rules: ModeRules,
        Context {
            device,
            right_to_left,
            ..
        }: Context,
    ) {
        self.rounding = None;
        self.twip_rest = Length::ZERO;
        self.halves_away_from = None;
        self.text_rest = Length::ZERO;
        self.outer_place = None;
        let total: Length = widths.iter().copied().sum();
        let start = self.start(column, total, rules);
        // The lines of a left-aligned table are drawn from the column edge rounded to the
        // device grid: to the nearest dot, a half as the target's quirks `TableLines` and
        // `TableEdgeHalves` say.
        match self.props.alignment {
            Some(TableAlignment::Start) | None => {
                let left = column.left;
                let rounded = device.table_line_edge(left, self.takes_edge_halves(column));
                self.rounding = Some(left - rounded);
                if !self.right_to_left() {
                    let shift = self.edge_shift(rules);
                    self.twip_rest = shift.up_to_whole(Length::UNITS_PER_TWIP) - shift;
                }
                self.text_rest = self.whole_twip_border_text(&device, rules);
            }
            Some(TableAlignment::Center) if !self.right_to_left() => {
                if rules.aligns_table_edge() {
                    self.outer_place = self.fixed_outer_edge(&device, column, total);
                    self.round_outer_edge(&device, start, rules);
                    self.text_rest = device.edge_text_gain(self.edge_shift(rules));
                } else {
                    self.round_column_edge(&device, column, start);
                    self.text_rest = self.whole_twip_text(&device, column, start);
                }
            }
            Some(TableAlignment::Center | TableAlignment::End) => {}
        }
        self.lines = std::iter::once(start)
            .chain(widths.iter().scan(start, |x, &width| {
                *x += width;
                Some(*x)
            }))
            .collect();
        if self.right_to_left() {
            self.mirror(column, rules, right_to_left);
        }
    }

    /// Mirrors the grid of a right-to-left table across the text column, so that its cells
    /// run from the right and its leading edge, with the indent, is at the right. In a
    /// right-to-left `section`, from mode 15, a table that then starts left of the column
    /// starts at the column's left edge and goes over its right edge instead, whatever its
    /// indent and alignment.
    fn mirror(&mut self, column: &Column, rules: ModeRules, section: bool) {
        let axis = column.left * 2 + column.width;
        for line in &mut self.lines {
            *line = axis - *line;
        }
        let over = column.left - self.left_edge();
        if over > Length::ZERO && section && rules.starts_wide_right_to_left_table_at_left() {
            for line in &mut self.lines {
                *line += over;
            }
        }
    }

    /// Whether the cells run from right to left (`w:bidiVisual`).
    pub(super) fn right_to_left(&self) -> bool {
        self.props.right_to_left == Some(true)
    }

    /// The widths of the grid columns. Without a grid, the cells of the first row give them.
    /// A column without a width takes the width that a cell asks for that starts there and
    /// spans one column, where a percent counts from the table's width, and the columns that
    /// still have none share the rest of the table's width. The table's width is its own
    /// preferred width, or the width of the room it sits in.
    fn column_widths(&mut self, room: Length, rules: ModeRules) -> Vec<Length> {
        let mut widths = self.grid_widths(room, rules);
        let fixed = self.props.layout == Some(crate::table::TableLayout::Fixed);
        if fixed && let Some(spacing) = self.table_rules.cell_width_spacing(self.spacing()) {
            let last = widths.len().saturating_sub(1);
            for (column, width) in widths.iter_mut().enumerate() {
                if let Some(cell) = self.cell_length(column) {
                    let edges = i64::from(column == 0) + i64::from(column == last);
                    *width = cell + spacing * (2 + edges);
                }
            }
        }
        widths
    }

    /// The widths that the cells give the columns of a table of automatic layout at the top
    /// level, without cell spacing and without a preferred width, whose saved grid `grid`
    /// disagrees with them: each column takes the widest width in twips of a cell of one column
    /// that starts there ([`cell_widths`]). `None` when a column has no such cell, when the
    /// widths are the grid's, when a cell's content does not fit the columns that it spans
    /// ([`Self::cells_hold_their_content`] of the least widths `least`), or when their
    /// sum does not fit the room from the table's start to the text column's right edge, which
    /// from mode 15 ends half the last cell's right line before that edge, and before mode 15
    /// the last cell's right margin after it.
    fn fitting_cells(
        &self,
        grid: &[Length],
        column: &Column,
        rules: ModeRules,
        least: &[Vec<Length>],
    ) -> Option<Vec<Length>> {
        if !self.fits_to_content(column) {
            return None;
        }
        let cells = cell_widths(self.table, grid.len())?;
        if cells == grid || least.is_empty() {
            return None;
        }
        if !self.cells_hold_their_content(&cells, least) {
            return None;
        }
        let room = self.room_from_start(column, rules)?;
        (cells.iter().copied().sum::<Length>() <= room).then_some(cells)
    }

    /// Whether the table fits its columns to their content from its cells: a table of automatic
    /// layout at the top level of `column`, without cell spacing and without a preferred width
    /// in twips above zero or in percent.
    fn fits_to_content(&self, column: &Column) -> bool {
        let fixed = self.props.layout == Some(crate::table::TableLayout::Fixed);
        let preferred = self
            .props
            .width
            .is_some_and(|width| width != PreferredWidth::Length(Length::ZERO));
        !(fixed || preferred || column.cell.is_some() || self.spacing().is_some())
    }

    /// The room of the columns of a table that fits them to their content, from the table's
    /// start to the right edge of `column`: from mode 15 (`rules`) less half the last cell's
    /// right line, and before mode 15 with the last cell's right margin added. The start is the
    /// indent of a table aligned to the start, with the shift of its first cell.
    fn room_from_start(&self, column: &Column, rules: ModeRules) -> Option<Length> {
        let slots = self.build_slots(0, PageEdges::default());
        let (first, end) = (slots.first()?, slots.last()?);
        let (_, right) = outer_room_edges(first, end, rules);
        Some(column.width + right - self.start_indent() - self.indent_shift(rules))
    }

    /// The indent of a table aligned to the start, else zero.
    fn start_indent(&self) -> Length {
        match self.props.alignment {
            Some(TableAlignment::Start) | None => self.props.indent.unwrap_or(Length::ZERO),
            Some(TableAlignment::Center | TableAlignment::End) => Length::ZERO,
        }
    }

    /// The widths of the columns of a table that fits them to its content and does not float,
    /// whose saved grid `grid` is wider than its room ([`Self::room_from_start`]): each column
    /// keeps its least width, and the columns share the rest of the room in proportion to their
    /// asked width less their least width. A column's least width is the widest least width in
    /// `least` (by row and cell) of a cell of one column that starts there, with the cell's
    /// left and right margins; it asks for the widest width in twips of such a cell, else its
    /// saved width, and at least its least width. The asked widths themselves where they fit the
    /// room. `None` when `least` is empty, when the grid fits the room or the text column from
    /// the table's start (a grid that the target fitted stays within that column whatever the
    /// table's lines, even where the room, less the lines and the shift of a right-to-left table,
    /// is a little narrower), or when the least widths do not fit the room.
    fn wide_grid(
        &self,
        grid: &[Length],
        column: &Column,
        rules: ModeRules,
        least: &[Vec<Length>],
    ) -> Option<Vec<Length>> {
        if least.is_empty() || self.props.placement.is_some() || !self.fits_to_content(column) {
            return None;
        }
        let room = self.room_from_start(column, rules)?;
        if grid.iter().copied().sum::<Length>() <= room.max(column.width - self.start_indent()) {
            return None;
        }
        let least: Vec<Length> = (0..grid.len())
            .map(|index| self.column_least_width(index, least))
            .collect();
        let asked: Vec<Length> = grid
            .iter()
            .zip(&least)
            .enumerate()
            .map(|(index, (saved, least))| {
                widest_cell_width(self.table, index)
                    .unwrap_or(*saved)
                    .max(*least)
            })
            .collect();
        let least_total: Length = least.iter().copied().sum();
        let asked_total: Length = asked.iter().copied().sum();
        if least_total > room {
            return None;
        }
        if asked_total <= room {
            return Some(asked);
        }
        let (rest, over) = (room - least_total, asked_total - least_total);
        asked
            .iter()
            .zip(&least)
            .map(|(asked, least)| Some(*least + share(*asked - *least, rest, over)?))
            .collect()
    }

    /// The least width of the grid column `column`: the widest least width in `least` (by row
    /// and cell) of a cell of one column that starts there, with the cell's own left and right
    /// margins.
    fn column_least_width(&self, column: usize, least: &[Vec<Length>]) -> Length {
        let mut widest = Length::ZERO;
        for (index, row) in self.table.rows.iter().enumerate() {
            let mut start = row.grid_before;
            for (cell_index, cell) in row.cells.iter().enumerate() {
                if start == column && cell.span == NonZeroUsize::MIN {
                    let content = least
                        .get(index)
                        .and_then(|cells| cells.get(cell_index))
                        .copied()
                        .unwrap_or(Length::ZERO);
                    let margins = self.own_margins(index, cell);
                    widest = widest.max(content + margins.left + margins.right);
                }
                start += cell.span.get();
            }
        }
        widest
    }

    /// Whether each cell holds its content's least width in `least` (by row and cell) with its
    /// left and right margins within the widths `cells` of the grid columns that it spans.
    fn cells_hold_their_content(&self, cells: &[Length], least: &[Vec<Length>]) -> bool {
        self.table.rows.iter().enumerate().all(|(index, row)| {
            let mut start = row.grid_before;
            row.cells.iter().enumerate().all(|(cell_index, cell)| {
                let spanned: Length = cells
                    .iter()
                    .skip(start)
                    .take(cell.span.get())
                    .copied()
                    .sum();
                start += cell.span.get();
                let content = least
                    .get(index)
                    .and_then(|cells| cells.get(cell_index))
                    .copied()
                    .unwrap_or(Length::ZERO);
                let margins = self.own_margins(index, cell);
                content + margins.left + margins.right <= spanned
            })
        })
    }

    /// The length that a cell of one column gives the grid column `column`, from the first row
    /// with one, or none.
    fn cell_length(&self, column: usize) -> Option<Length> {
        self.table.rows.iter().find_map(|row| {
            let mut start = row.grid_before;
            row.cells.iter().find_map(|cell| {
                let here = start;
                start += cell.span.get();
                cell.width.and_then(PreferredWidth::length).filter(|width| {
                    here == column && cell.span == NonZeroUsize::MIN && *width > Length::ZERO
                })
            })
        })
    }

    /// The table's grid columns, or its first row's cell widths without a grid, with the
    /// columns of no width given a share of the table's width.
    fn grid_widths(&mut self, room: Length, rules: ModeRules) -> Vec<Length> {
        let mut widths: Vec<Length> = if self.table.grid.is_empty() {
            self.table.rows.first().map_or_else(Vec::new, |row| {
                row.cells
                    .iter()
                    .map(|cell| {
                        cell.width
                            .and_then(PreferredWidth::length)
                            .unwrap_or(Length::ZERO)
                    })
                    .collect()
            })
        } else {
            self.table.grid.clone()
        };
        self.columns = widths.len();
        if widths.iter().all(|width| *width > Length::ZERO) {
            return widths;
        }
        let table = self.preferred_table_width(room, rules).unwrap_or(room);
        if self.has_explicit_table_width()
            && widths.iter().all(|width| *width <= Length::ZERO)
            && let Some(scaled) = self.scaled_percent_columns(widths.len(), table)
        {
            return scaled;
        }
        for (column, width) in widths.iter_mut().enumerate() {
            if *width <= Length::ZERO {
                *width = self.asked_width(column, table);
            }
        }
        let missing = widths
            .iter()
            .filter(|width| **width <= Length::ZERO)
            .count();
        let rest = table
            - widths
                .iter()
                .copied()
                .filter(|width| *width > Length::ZERO)
                .sum::<Length>();
        if let Ok(missing @ 1..) = i64::try_from(missing) {
            let share = rest.max(Length::ZERO).div_toward_zero(missing);
            for width in widths.iter_mut().filter(|width| **width <= Length::ZERO) {
                *width = share;
            }
        }
        widths
    }

    /// Whether the table sets an explicit positive preferred width (`w:tblW`).
    fn has_explicit_table_width(&self) -> bool {
        match self.props.width {
            Some(PreferredWidth::Length(length)) => length > Length::ZERO,
            Some(PreferredWidth::Percent(pct)) => pct > 0,
            None => false,
        }
    }

    /// The table's preferred width resolved against its room: for `w:type="pct"`, from mode 15
    /// the room minus half the outer left and right borders, and before mode 15 the room plus
    /// the first cell's left margin and the last cell's right margin.
    fn preferred_table_width(&self, room: Length, rules: ModeRules) -> Option<Length> {
        let base = match self.props.width? {
            PreferredWidth::Length(length) => return Some(length),
            PreferredWidth::Percent(_) => self.percent_room(room, rules),
        };
        self.props.width?.of(base)
    }

    /// The 100% width against which a percentage `w:tblW` resolves for `rules`.
    fn percent_room(&self, room: Length, rules: ModeRules) -> Length {
        let slots = self.build_slots(0, PageEdges::default());
        let (Some(first), Some(last)) = (slots.first(), slots.last()) else {
            return room;
        };
        let (left, right) = outer_room_edges(first, last, rules);
        (room + left + right).max(Length::ZERO)
    }

    /// When every column asks for a positive percentage width (`w:tcW w:type="pct"`), resolves
    /// them against `table` in whole twips: sums below 5,000 (100%) scale proportionally to fill
    /// `table`, and sums above 5,000 clamp left to right at 5,000.
    fn scaled_percent_columns(&self, count: usize, table: Length) -> Option<Vec<Length>> {
        let pcts: Vec<i64> = (0..count)
            .map(|column| match self.asked_preferred(column) {
                Some(PreferredWidth::Percent(p)) if p > 0 => Some(p),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let sum: i64 = pcts.iter().copied().sum();
        let table_twips = f_office_units::div_round(table.units(), Length::UNITS_PER_TWIP);
        let full = f_office_units::scale::FIFTIETHS_PER_PERCENT * f_office_units::scale::PERCENT;
        let denom = sum.min(full).max(1);
        let mut remaining = full;
        pcts.into_iter()
            .map(|pct| {
                let kept = if sum <= full {
                    pct
                } else {
                    let take = pct.min(remaining);
                    remaining -= take;
                    take
                };
                let twips = f_office_units::div_round(table_twips.checked_mul(kept)?, denom);
                Length::from_twips(twips)
            })
            .collect()
    }

    /// The preferred width that a cell asks for which starts at a grid column and spans only it.
    fn asked_preferred(&self, column: usize) -> Option<PreferredWidth> {
        self.table.rows.iter().find_map(|row| {
            let mut start = row.grid_before;
            row.cells.iter().find_map(|cell| {
                let here = start;
                start += cell.span.get();
                cell.width
                    .filter(|_| here == column && cell.span == NonZeroUsize::MIN)
            })
        })
    }

    /// The width that a cell asks for which starts at a grid column and spans only it, with a
    /// percent of the table's width, or 0.
    fn asked_width(&self, column: usize, table: Length) -> Length {
        self.asked_preferred(column)
            .and_then(|width| width.of(table))
            .unwrap_or(Length::ZERO)
    }

    /// The x of the first grid line. In a mode before 15, the text of the first cell lines up
    /// with the indent, so the grid line sits one cell margin further left, and a right-aligned
    /// table extends its trailing cell margin past the trailing column edge. From mode 15, the
    /// outer edge of the border sits at the alignment edge: left-aligned shifts right by half
    /// the left border (or `leading_shift` for RTL), centered shifts by half the difference of
    /// half outer borders (or half `leading_shift` for RTL), and LTR right-aligned shifts left
    /// by half the right border.
    fn start(&self, column: &Column, total: Length, rules: ModeRules) -> Length {
        let (left, width) = (column.left, column.width);
        match self.props.alignment {
            Some(TableAlignment::Center) => {
                left + (width - total).div_toward_zero(2)
                    + self.align_shift(crate::props::Align::Center, false, rules)
            }
            Some(TableAlignment::End) => {
                left + width - total + self.align_shift(crate::props::Align::End, false, rules)
            }
            Some(TableAlignment::Start) | None => {
                let indent = self.props.indent.unwrap_or(Length::ZERO);
                left + indent + self.indent_shift(rules)
            }
        }
    }

    /// Horizontal shift of an aligned table's first grid line (`floating = false` for inline
    /// `Center`/`End` before RTL mirroring; `floating = true` for floating `Start`/`Center`/`End`
    /// already resolved for page parity).
    pub(super) fn align_shift(
        &self,
        align: crate::props::Align,
        floating: bool,
        rules: ModeRules,
    ) -> Length {
        let slots = self.build_slots(0, PageEdges::default());
        let (Some(first), Some(last)) = (slots.first(), slots.last()) else {
            return Length::ZERO;
        };
        if rules.aligns_table_edge() {
            if self.right_to_left() {
                self.rtl_edge_align_shift(align, floating, first, rules)
            } else {
                self.ltr_edge_align_shift(align, floating, first, last)
            }
        } else {
            self.margin_align_shift(align, floating, first, last)
        }
    }

    /// Border shift for an LTR aligned inline or floating table from mode 15 on.
    fn ltr_edge_align_shift(
        &self,
        align: crate::props::Align,
        floating: bool,
        first: &Slot,
        last: &Slot,
    ) -> Length {
        use crate::props::Align;
        let half_left = width(first.borders.left).div_toward_zero(2);
        let half_right = if let Some(border) = last.borders.right {
            border.width.div_toward_zero(2)
        } else if floating && self.row_borders(0).right != Some(Side::Nil) {
            crate::params::FLOATING_UNBORDERED_RIGHT_HALF
        } else {
            Length::ZERO
        };
        match align {
            Align::Start | Align::Inside => half_left,
            Align::Center => (half_left - half_right).div_toward_zero(2),
            Align::End | Align::Outside => -half_right,
        }
    }

    /// Border shift for an RTL aligned inline or floating table from mode 15 on.
    fn rtl_edge_align_shift(
        &self,
        align: crate::props::Align,
        floating: bool,
        first: &Slot,
        rules: ModeRules,
    ) -> Length {
        use crate::props::Align;
        if !floating {
            return match align {
                Align::Center => self
                    .leading_shift(rules)
                    .map_or(Length::ZERO, |shift| shift.div_toward_zero(2)),
                _ => Length::ZERO,
            };
        }
        let inside = self.floating_inside_shift(rules).unwrap_or(Length::ZERO);
        let half_leading = self
            .table_rules
            .leading_and_inside(|| width(first.borders.right).div_toward_zero(2))
            .unwrap_or(Length::ZERO);
        match align {
            Align::Start | Align::Inside => inside,
            Align::Center => inside - half_leading.div_toward_zero(2),
            Align::End | Align::Outside => inside - half_leading,
        }
    }

    /// Cell-margin shift for an aligned inline or floating table before mode 15.
    fn margin_align_shift(
        &self,
        align: crate::props::Align,
        floating: bool,
        first: &Slot,
        last: &Slot,
    ) -> Length {
        use crate::props::Align;
        if self.right_to_left() {
            match (floating, align) {
                (false, Align::End | Align::Outside) => last.margins.left,
                (true, Align::Center) => first.margins.right.div_toward_zero(2),
                (true, Align::End | Align::Outside) => first.margins.right,
                _ => Length::ZERO,
            }
        } else {
            match align {
                Align::Start | Align::Inside => -first.margins.left,
                Align::Center => Length::ZERO,
                Align::End | Align::Outside => last.margins.right,
            }
        }
    }

    /// How far the first grid line of a table in the text at its leading edge lies in from its
    /// indent (`rules`): [`Self::leading_shift`] for a right-to-left table where the target
    /// takes it, else [`Self::edge_shift`].
    fn indent_shift(&self, rules: ModeRules) -> Length {
        self.leading_shift(rules)
            .unwrap_or_else(|| self.edge_shift(rules))
    }

    /// How far the leading grid line of a right-to-left table at its leading edge lies in from
    /// the indent from mode 15 (`rules`), where the target places it by the lines of its first
    /// row's first and last cell: half the first cell's line at the leading edge, its own or
    /// else the table's, plus half the last cell's line that the file calls left, its own or
    /// else the table's vertical line between cells, which in a row of one cell is the line at
    /// the leading edge again. `None` for another table, before mode 15 and where the target
    /// takes the rule of a table from the left ([`Self::edge_shift`]).
    ///
    /// The slots of a right-to-left table are mirrored: a cell's line that the file calls left
    /// is on its slot's right.
    fn leading_shift(&self, rules: ModeRules) -> Option<Length> {
        if !self.right_to_left() || !rules.aligns_table_edge() {
            return None;
        }
        let slots = self.build_slots(0, PageEdges::default());
        let (first, last) = (slots.first()?, slots.last()?);
        self.table_rules.leading_and_inside(|| {
            width(first.borders.right).div_toward_zero(2)
                + width(last.own_borders.right).div_toward_zero(2)
        })
    }

    /// How far the leftmost grid line of a floating table placed at an offset from its anchor
    /// lies right of that offset (`rules`): [`Self::floating_inside_shift`] for a right-to-left
    /// table where the target takes it, else [`Self::edge_shift`].
    pub(super) fn offset_shift(&self, rules: ModeRules) -> Length {
        self.floating_inside_shift(rules)
            .unwrap_or_else(|| self.edge_shift(rules))
    }

    /// How far the leftmost grid line of a floating right-to-left table placed at an offset lies
    /// left of that offset from mode 15 (`rules`), as a negative length, where the target places
    /// it by the lines of its first row's cells: half the last cell's line that the file calls
    /// left, its own or else the table's vertical line between cells, which in a row of one cell
    /// is the line at the leading edge. The line at the leading edge does not count, as it does
    /// for a table in the text ([`Self::leading_shift`]). `None` for another table, before mode
    /// 15 and where the target takes the rule of a table from the left ([`Self::edge_shift`]).
    fn floating_inside_shift(&self, rules: ModeRules) -> Option<Length> {
        if !self.right_to_left() || !rules.aligns_table_edge() {
            return None;
        }
        let slots = self.build_slots(0, PageEdges::default());
        let last = slots.last()?;
        self.table_rules
            .leading_and_inside(|| -width(last.own_borders.right).div_toward_zero(2))
    }

    /// A centered table whose outer edge sits at its place (`rules`) and whose cells run from
    /// left to right takes its lines from the dot that [`crate::grid::Device::outer_edge_dot`]
    /// gives the outer edge of its left border, half the border left of its first grid line
    /// `start`, with its fixed-point place ([`Self::outer_place`]). The half border is rounded
    /// up to whole twips, as in a left-aligned table.
    fn round_outer_edge(&mut self, device: &crate::grid::Device, start: Length, rules: ModeRules) {
        let shift = self.edge_shift(rules);
        let outer = start - shift;
        let Some(rounded) = device.outer_edge_dot(outer, self.outer_place) else {
            return;
        };
        self.rounding = Some(outer - rounded);
        self.twip_rest = shift.up_to_whole(Length::UNITS_PER_TWIP) - shift;
    }

    /// The outer edge of a centered table whose outer edge sits at its place and whose cells
    /// run from left to right, in fixed-point points where the device keeps one: half of the
    /// free width of `column` less the average outer half border, a grid `total` wide
    /// ([`crate::grid::Device::centered_outer_edge`]).
    fn fixed_outer_edge(
        &self,
        device: &crate::grid::Device,
        column: &Column,
        total: Length,
    ) -> Option<crate::grid::FixedPlace> {
        let slots = self.build_slots(0, PageEdges::default());
        let (Some(first), Some(last)) = (slots.first(), slots.last()) else {
            return None;
        };
        let half_left = width(first.borders.left).div_toward_zero(2);
        let half_right = width(last.borders.right).div_toward_zero(2);
        device.centered_outer_edge(
            (column.origin, column.left),
            (column.width, total),
            (half_left + half_right).div_toward_zero(2),
        )
    }

    /// Whether `column`'s left edge on exactly half a dot takes the dot that the target's
    /// `TableEdgeHalves` says: the edge of the page's text column for a table in it, and the
    /// table's own place for a floating table placed at an offset across. Not a floating table
    /// aligned across, such as a centered one, whose place lies apart from F-Office's by a
    /// fraction of a twip, and not a nested table, whose column's edge is a cell's text edge.
    fn takes_edge_halves(&self, column: &Column) -> bool {
        column.cell.is_none()
            && self
                .props
                .placement
                .is_none_or(|place| place.x_align.is_none())
    }

    /// A centered table before mode 15 whose cells run from left to right takes its lines from
    /// the dot that [`crate::grid::Device::column_edge_dot`] gives the left edge of the text
    /// column. Its first grid line `start` lies half the free width right of that edge; the
    /// half twip of an odd free width is dropped toward the left, and a line's center on
    /// exactly half a dot is rounded away from the edge's dot.
    fn round_column_edge(&mut self, device: &crate::grid::Device, column: &Column, start: Length) {
        let left = column.left;
        let Some(rounded) = device.column_edge_dot(left, self.takes_edge_halves(column)) else {
            return;
        };
        self.rounding = Some(left - rounded);
        self.twip_rest = half_twip_rest(start, left);
        self.halves_away_from = Some(rounded);
    }

    /// What the text of a centered table's cells before mode 15, whose cells run from left to
    /// right, loses when the table's first grid line `start` is put on a whole twip past the
    /// left edge of the text column: the half twip of an odd free width, dropped toward the
    /// left, as [`crate::grid::Device::centered_text_loss`] says.
    fn whole_twip_text(
        &self,
        device: &crate::grid::Device,
        column: &Column,
        start: Length,
    ) -> Length {
        let _ = self;
        device.centered_text_loss(half_twip_rest(start, column.left))
    }

    /// What the upright text of the cells of a table whose outer edge sits at its place
    /// (`rules`) and whose cells run from left to right gains when half its left border, by
    /// which its first grid line lies right of its outer edge, is rounded up to whole twips, as
    /// [`crate::grid::Device::edge_text_gain`] says. Any other table gains nothing.
    fn whole_twip_border_text(&self, device: &crate::grid::Device, rules: ModeRules) -> Length {
        if !rules.aligns_table_edge() || self.right_to_left() {
            return Length::ZERO;
        }
        device.edge_text_gain(self.edge_shift(rules))
    }

    /// How far the first grid line of a left-aligned table lies right of its indent.
    ///
    /// [`TableGrid::new`] asks for it before the grid lines are set; it reads none of the
    /// fields of the first row's slots that the lines give.
    pub(super) fn edge_shift(&self, rules: ModeRules) -> Length {
        match self.build_slots(0, PageEdges::default()).first() {
            Some(slot) if rules.aligns_table_edge() => width(slot.borders.left).div_toward_zero(2),
            // An explicit indent fixes the first cell text start; an absent indent fixes
            // the grid at the column edge. Cell spacing keeps its earlier rule unless the
            // quirk extends the rule to it.
            Some(slot)
                if let Some(slot) =
                    self.table_rules.fixed_text_start(slot, slot.gaps.is_some())
                    && slot.left_margin_set =>
            {
                match (self.props.indent, slot.gaps) {
                    (None, _) => Length::ZERO,
                    (Some(_), None) => -slot
                        .margins
                        .left
                        .max(width(slot.borders.left).div_toward_zero(2)),
                    (Some(_), Some(gaps)) => {
                        -(slot.margins.left + gaps.left + width(slot.borders.left))
                    }
                }
            }
            Some(slot) => -slot.margins.left,
            None => Length::ZERO,
        }
    }

    /// The x of the table's leftmost grid line.
    pub(super) fn left_edge(&self) -> Length {
        self.lines.iter().copied().min().unwrap_or(Length::ZERO)
    }

    /// The width of the table between its outer grid lines.
    pub(super) fn width(&self) -> Length {
        self.lines.iter().copied().max().unwrap_or(Length::ZERO) - self.left_edge()
    }

    fn line(&self, index: usize) -> Length {
        self.lines
            .get(index)
            .or(self.lines.last())
            .copied()
            .unwrap_or(Length::ZERO)
    }

    /// The cells of a row with the grid columns that they cover.
    fn spans(&self, row: usize) -> &[Span<'t>] {
        self.spans.get(row).map_or(&[], Vec::as_slice)
    }

    /// The first cell of a row in the order of the markup, with what the table style gives
    /// the paragraphs of the cell.
    pub(super) fn first_cell(&self, row: usize) -> Option<(&'t crate::table::Cell, TableStyle)> {
        let span = *self.spans(row).first()?;
        Some((span.cell, self.region_style(row, span)))
    }

    /// The line whose room the content of the cell `span` of a row below `above` keeps, for a
    /// cell with its own top line `own` that meets the line `top` there.
    ///
    /// Below the header rows, from the mode that keeps it, the row's content keeps the room of
    /// the line between it and the row before it in the table. Below the row before it on one
    /// page, a cell meets the bottom line of each cell above it, and on a target that gives it
    /// their room, its content starts below the widest of them.
    fn room_line(
        &self,
        row: usize,
        span: Span<'t>,
        above: Above,
        (own, top): (Option<Border>, Option<Border>),
    ) -> Option<Border> {
        match above {
            Above::Headers(HeaderRoom::RowBefore) => {
                heavier(own, self.bottom_above(row, span.first, Above::Row))
            }
            Above::Row => self
                .table_rules
                .cells_above(|| heavier(own, self.widest_bottom_above(row, span)))
                .unwrap_or(top),
            _ => top,
        }
    }

    /// Builds the slots of a row that stands at the page's edges `edges`.
    fn build_slots(&self, row: usize, edges: PageEdges) -> Vec<Slot<'t>> {
        let spans = self.spans(row);
        let own: Vec<Sides<Option<Border>>> = spans
            .iter()
            .map(|span| self.own_borders(row, *span, edges))
            .collect();
        let side = |i: Option<usize>, pick: fn(&Sides<Option<Border>>) -> Option<Border>| {
            i.and_then(|i| own.get(i)).and_then(pick)
        };
        let spacing = self.spacing();
        let edge = spans.len().saturating_sub(1);
        let largest = self.largest_margins(row, spans, &own);
        spans
            .iter()
            .enumerate()
            .map(|(i, span)| {
                let mine = own.get(i).copied().unwrap_or_default();
                let merged_above = row > 0 && self.merge_joins(row - 1, span.first);
                // A row that starts a page meets no line of the row above it there, and a row
                // below the header rows that repeat at the top of a page meets the bottom line
                // of the last of them.
                let above = self.bottom_above(row, span.first, edges.above);
                let top = heavier(mine.top, above);
                let room_line = self.room_line(row, *span, edges.above, (mine.top, top));
                // A cell that goes on with a merge below the cell above it has no top line, but
                // at the top of a page, or below the header rows that repeat there, it starts
                // the region's part there and takes its own top line, as every cell of a row
                // that starts a page does.
                let joined_above = merged_above && edges.above == Above::Row;
                let margins = self.margins(row, span.cell, largest);
                let (own_room, edge_room) =
                    self.top_rooms(row, *span, edges, (mine.top, room_line));
                let style = self.region_style(row, *span);
                let shading = self.fill_shading(row, *span, &style, merged_above);
                Slot {
                    cell: span.cell,
                    prev_cell: i.checked_sub(1).and_then(|j| spans.get(j)).map(|s| s.cell),
                    next_cell: spans.get(i + 1).map(|s| s.cell),
                    style,
                    shading,
                    first: span.first,
                    row,
                    merge_above: MergeAbove::of(merged_above, joined_above),
                    merged_below: self.merge_joins(row, span.first),
                    left: self.line(span.first),
                    right: self.line(span.end),
                    edge: self.left_edge(),
                    rounding: self.rounding,
                    twip_rest: self.twip_rest,
                    halves_away_from: self.halves_away_from,
                    text_rest: self.text_rest,
                    outer_place: self.outer_place,
                    margins,
                    left_margin_set: span.cell.margins.left.is_some()
                        || self.row_margins(row).left.is_some()
                        || self.table_rules.unset_side_margin().is_some(),
                    // With cell spacing, each cell keeps its own borders. Its box lies twice
                    // the spacing inside the table's lines and the spacing inside the grid
                    // lines between cells, so neighbor boxes are twice the spacing apart.
                    // Word draws the line between two rows, the wider of the two, from the upper
                    // row's bottom down, and the cell's content starts below that line or below
                    // the cell's own top line and its top margin, whichever is lower.
                    // A cell that goes on with a merged cell draws no line there, and on a target
                    // that gives it the room of that line all the same, its row takes it.
                    top_room: {
                        let room = if spacing.is_some() {
                            width(mine.top)
                        } else {
                            own_room.max(edge_room - margins.top)
                        };
                        if joined_above {
                            self.table_rules
                                .merged_top_room(room)
                                .unwrap_or(Length::ZERO)
                        } else {
                            room
                        }
                    },
                    bottom_room: self.bottom_room(row, *span, mine.bottom),
                    borders: if spacing.is_some() {
                        Sides {
                            top: mine.top.filter(|_| !joined_above),
                            ..mine
                        }
                    } else {
                        Sides {
                            top: top.filter(|_| !joined_above),
                            left: heavier(mine.left, side(i.checked_sub(1), |s| s.right)),
                            bottom: mine.bottom,
                            right: heavier(mine.right, side(Some(i + 1), |s| s.left)),
                        }
                    },
                    own_borders: mine,
                    top_parts: self.slot_top_parts(row, *span, mine.top, (joined_above, edges)),
                    gaps: spacing.map(|s| Gaps {
                        left: if i == 0 { s * 2 } else { s },
                        right: if i == edge { s * 2 } else { s },
                        // The first row's boxes lie twice the spacing below the table's top
                        // line, and those of a part that a page's top starts one spacing below
                        // the line that opens the part there, if any.
                        top: if row == 0 { s * 2 } else { s }
                            + width(self.opening_line(row, edges.above)),
                        bottom: s,
                        closing: self.closing_width(row),
                        spacing: s,
                    }),
                    sides: SideLines::default(),
                }
            })
            .map(|slot| {
                let mut slot = if self.right_to_left() {
                    slot.mirrored()
                } else {
                    slot
                };
                // The side lines follow the slot's left and right as they stand, mirrored or not.
                slot.sides = SideLines::of(&self.device, &slot);
                slot
            })
            .collect()
    }

    /// The regions of the table style that format a cell, in the order in which they apply:
    /// the whole table, the column bands, the row bands, the first and last column, the first
    /// and last row, and the corner cells. The table's look turns regions on and off. Bands
    /// leave out the first and last rows and columns that have their own formatting.
    fn regions(&self, row: usize, span: Span) -> Vec<Region> {
        let look = self.props.look.unwrap_or_default();
        let first_row = look.has(Look::FIRST_ROW) && row == 0;
        let last_row = look.has(Look::LAST_ROW) && row + 1 == self.table.rows.len();
        let first_col = look.has(Look::FIRST_COLUMN) && span.first == 0;
        let last_col = look.has(Look::LAST_COLUMN) && span.end >= self.columns;
        let mut out = vec![Region::WholeTable];
        if !look.has(Look::NO_COLUMN_BANDS) && !first_col && !last_col {
            let size = self.props.column_band.unwrap_or(NonZeroUsize::MIN);
            let skip = usize::from(look.has(Look::FIRST_COLUMN));
            let index = span.first.saturating_sub(skip) / size;
            out.push(band(index, Region::Band1Vert, Region::Band2Vert));
        }
        if !look.has(Look::NO_ROW_BANDS) && !first_row && !last_row {
            let size = self.props.row_band.unwrap_or(NonZeroUsize::MIN);
            let index = row.saturating_sub(usize::from(look.has(Look::FIRST_ROW))) / size;
            out.push(band(index, Region::Band1Horz, Region::Band2Horz));
        }
        let flags = [
            (first_col, Region::FirstCol),
            (last_col, Region::LastCol),
            (first_row, Region::FirstRow),
            (last_row, Region::LastRow),
            (first_row && first_col, Region::NwCell),
            (first_row && last_col, Region::NeCell),
            (last_row && first_col, Region::SwCell),
            (last_row && last_col, Region::SeCell),
        ];
        out.extend(
            flags
                .iter()
                .filter(|(on, _)| *on)
                .map(|(_, region)| *region),
        );
        out
    }

    /// The paragraph and run properties that the table style gives a cell, with the
    /// formatting of its regions.
    fn region_style(&self, row: usize, span: Span) -> TableStyle {
        let mut style = TableStyle {
            para: self.style.para.clone(),
            run: self.style.run.clone(),
            shading: self.style.shading,
            align: self.style.align,
            ..TableStyle::default()
        };
        for region in self.regions(row, span) {
            if let Some(region) = self.style.region(region) {
                style.para.apply(&region.para);
                style.run.apply(&region.run);
                if region.para.alignment.is_some() {
                    style.region_alignment = region.para.alignment;
                }
                if region.shading.is_some() {
                    style.shading = region.shading;
                }
                if region.align.is_some() {
                    style.align = region.align;
                }
            }
        }
        style
    }

    /// The cell of a row that covers a grid column.
    /// The shading that a cell's fill draws: its own, else the one that its table style gives
    /// it, as the target's [`TableRules::cell_fill`] chooses between them. A cell that goes on
    /// with a merged cell draws its first cell's instead, on a target whose merged cells take
    /// their first cell's fill over all their rows.
    fn fill_shading(
        &self,
        row: usize,
        span: Span<'t>,
        style: &TableStyle,
        merged_above: bool,
    ) -> Option<Color> {
        let first_fill = || {
            let (start, first) = self.region_start(row, span);
            let style = self.region_style(start, first).shading;
            self.table_rules.cell_fill(first.cell.shading, style)
        };
        merged_above
            .then(|| self.table_rules.first_cell_fill(first_fill))
            .flatten()
            .unwrap_or_else(|| self.table_rules.cell_fill(span.cell.shading, style.shading))
    }

    /// The row and the cell that start the merged cell that the cell `span` of `row` goes on
    /// with: the nearest cell above it in its first grid column that does not go on with a
    /// merged cell above it.
    fn region_start(&self, row: usize, span: Span<'t>) -> (usize, Span<'t>) {
        let mut start = row;
        while start > 0 && self.merge_joins(start - 1, span.first) {
            start -= 1;
        }
        let first = self
            .spans(start)
            .iter()
            .find(|above| above.first == span.first)
            .copied()
            .unwrap_or(span);
        (start, first)
    }

    fn span_at(&self, row: usize, column: usize) -> Option<Span<'t>> {
        self.spans(row)
            .iter()
            .find(|span| (span.first..span.end).contains(&column))
            .copied()
    }

    /// Whether the cell of `row` that starts at the grid column `first` and the cell of the next
    /// row that starts there form one merged region: the cell of `row` is merged (`w:vMerge`)
    /// and the cell below goes on with it. A cell that goes on with a merge below a cell of the
    /// same column that merges nothing, or below no cell of that column, stands on its own. The
    /// flags of a slot that the cell is merged above and below both take this.
    fn merge_joins(&self, row: usize, first: usize) -> bool {
        let starts = |row: usize| {
            self.spans(row)
                .iter()
                .find(|span| span.first == first)
                .map(|span| span.cell.merge)
        };
        matches!(starts(row), Some(Some(_))) && starts(row + 1) == Some(Some(Merge::Continue))
    }

    /// Whether the row below a row with this slot has cells, but none over the slot's grid
    /// columns, as below a cell over the columns that a shorter row leaves out
    /// (`w:gridBefore`, `w:gridAfter`).
    pub(super) fn open_below(&self, row: usize, slot: &Slot) -> bool {
        let below = self.spans(row + 1);
        let end = slot.first + slot.cell.span.get();
        !below.is_empty()
            && !below
                .iter()
                .any(|span| span.first < end && slot.first < span.end)
    }

    /// The bottom border of the cell above a grid column of a row, in the row that stands
    /// above it on its page (`above`): the row before it, none, or the last of the header rows
    /// that repeat at the top of the page.
    fn bottom_above(&self, row: usize, column: usize, above: Above) -> Option<Border> {
        let above = match above {
            Above::Row => row.checked_sub(1)?,
            Above::Nothing => return None,
            Above::Headers(_) => self.headers.min(row).checked_sub(1)?,
        };
        let span = self.span_at(above, column)?;
        self.own_borders(above, span, PageEdges::default()).bottom
    }

    /// The rooms above the content of the cell of `span` in row `row`: that of its own top side
    /// `own_top`, and that of the edge at the row's top. The edge's is the largest width and
    /// space of the sides that meet there, whichever line `line` the edge draws: the cell's own
    /// and, below the row before it, the bottom side of the cell above.
    fn top_rooms(
        &self,
        row: usize,
        span: Span,
        edges: PageEdges,
        (own_top, line): (Option<Border>, Option<Border>),
    ) -> (Length, Length) {
        let own = line_room(own_top).max(self.own_spaces(row, span).0);
        let above = if edges.above == Above::Row {
            self.bottom_room_above(row, span.first)
        } else {
            Length::ZERO
        };
        (own, above.max(line_room(line)).max(own))
    }

    /// The room that the bottom side of the cell of `span` in row `row` takes below a row at the
    /// bottom of the table or page.
    fn bottom_room(&self, row: usize, span: Span, bottom: Option<Border>) -> Length {
        if self.spacing().is_some() {
            width(bottom)
        } else {
            line_room(bottom).max(self.own_spaces(row, span).1)
        }
    }

    /// The room that the bottom side of the cell above grid column `column`, in the row before
    /// `row`, keeps above the content of row `row`: the width and the space of its line, or the
    /// space of its side of `none`.
    fn bottom_room_above(&self, row: usize, column: usize) -> Length {
        let Some(above) = row.checked_sub(1) else {
            return Length::ZERO;
        };
        self.span_at(above, column).map_or(Length::ZERO, |span| {
            let line = self.own_borders(above, span, PageEdges::default()).bottom;
            line_room(line).max(self.own_spaces(above, span).1)
        })
    }

    /// The widest bottom border of the cells of the row before `row` that cover one of the
    /// grid columns of `span`, by the rule of two lines that meet ([`heavier`]).
    fn widest_bottom_above(&self, row: usize, span: Span) -> Option<Border> {
        let above = row.checked_sub(1)?;
        self.spans(above)
            .iter()
            .filter(|cell| cell.first < span.end && span.first < cell.end)
            .map(|cell| self.own_borders(above, *cell, PageEdges::default()).bottom)
            .fold(None, heavier)
    }

    /// The parts of the top line of the cell `span` of `row`, on a target whose cells above
    /// draw their own bottom lines along their widths ([`Self::top_parts`]): none with cell
    /// spacing, in a cell `joined_above` by a merge, or where the row meets no row above it.
    fn slot_top_parts(
        &self,
        row: usize,
        span: Span,
        own: Option<Border>,
        (joined_above, edges): (bool, PageEdges),
    ) -> Vec<TopPart> {
        if self.spacing().is_some() || joined_above || edges.above != Above::Row {
            return Vec::new();
        }
        self.table_rules
            .cells_above(|| self.top_parts(row, span, own))
            .unwrap_or_default()
    }

    /// The parts of the top line of the cell `span` of `row`, with its own top line `own`, where
    /// each cell of the row before it draws its own bottom line along its width: one part for
    /// each cell above, with that cell's grid lines and vertical lines, and one for each run of
    /// grid columns that no cell above covers, each the heavier of `own` and that cell's bottom
    /// line, with no part where neither is a line. None where one cell above covers the whole
    /// cell, whose top line is drawn whole.
    fn top_parts(&self, row: usize, span: Span, own: Option<Border>) -> Vec<TopPart> {
        let Some(above) = row.checked_sub(1) else {
            return Vec::new();
        };
        let cells = self.spans(above);
        if cells
            .iter()
            .any(|cell| cell.first <= span.first && span.end <= cell.end)
        {
            return Vec::new();
        }
        let lines: Vec<Sides<Option<Border>>> = cells
            .iter()
            .map(|cell| self.own_borders(above, *cell, PageEdges::default()))
            .collect();
        let line = |i: Option<usize>, pick: fn(&Sides<Option<Border>>) -> Option<Border>| {
            i.and_then(|i| lines.get(i)).and_then(pick)
        };
        let mut parts = Vec::new();
        let mut column = span.first;
        while column < span.end {
            let at = cells
                .iter()
                .position(|cell| (cell.first..cell.end).contains(&column));
            let (first, end, bottom, sides) =
                if let Some((i, cell)) = at.and_then(|i| cells.get(i).map(|cell| (i, cell))) {
                    (
                        cell.first,
                        cell.end,
                        line(Some(i), |s| s.bottom),
                        (
                            heavier(
                                line(Some(i), |s| s.left),
                                line(i.checked_sub(1), |s| s.right),
                            ),
                            heavier(line(Some(i), |s| s.right), line(Some(i + 1), |s| s.left)),
                        ),
                    )
                } else {
                    let next = cells.iter().position(|cell| cell.first > column);
                    let before = next.unwrap_or(cells.len()).checked_sub(1);
                    (
                        before.and_then(|i| cells.get(i)).map_or(0, |cell| cell.end),
                        next.and_then(|i| cells.get(i))
                            .map_or(span.end, |cell| cell.first),
                        None,
                        (line(before, |s| s.right), line(next, |s| s.left)),
                    )
                };
            if let Some(border) = heavier(own, bottom) {
                parts.push(TopPart {
                    left: self.line(first),
                    right: self.line(end),
                    sides,
                    border,
                });
            }
            column = end.min(span.end);
        }
        parts
    }

    /// The cell margins of a row: the table's, with the row's exceptions over them.
    fn row_margins(&self, row: usize) -> crate::table::Margins {
        let mut margins = self.props.margins;
        if let Some(row) = self.table.rows.get(row) {
            margins.apply(&row.exceptions.margins);
        }
        margins
    }

    /// The borders of the table for a row: the table's, with the row's exceptions over them.
    fn row_borders(&self, row: usize) -> TableBorders {
        let mut borders = self.props.borders;
        if let Some(row) = self.table.rows.get(row) {
            borders.apply(&row.exceptions.borders);
        }
        borders
    }

    /// The margins of a cell of a row, with the row's margins over the table's and the
    /// cell's over them. A top or bottom side that none of them sets is 0; a left or right
    /// side takes the target's default side margin ([`TableRules::unset_side_margin`]) only
    /// when the table has no defined table style, else 0.
    fn own_margins(&self, row: usize, cell: &Cell) -> Sides<Length> {
        let mut margins = self.row_margins(row);
        margins.apply(&cell.margins);
        let unset_side = (!self.style.resolved)
            .then(|| self.table_rules.unset_side_margin())
            .flatten();
        let length = |m: Option<Length>| m.unwrap_or(Length::ZERO);
        Sides {
            top: length(margins.top),
            left: length(margins.left.or(unset_side)),
            bottom: length(margins.bottom),
            right: length(margins.right.or(unset_side)),
        }
    }

    /// The row's effective top and bottom cell margins beyond its widest own top and bottom
    /// borders. Each cell's own border and own margin sum together, so an unbordered cell's
    /// larger margin overlaps a neighbor cell's thicker border instead of stacking on top of it.
    /// On the bottom side, Word falls back to the table's outer bottom border (`tblBorders.bottom`)
    /// rather than `insideH` on every row.
    fn largest_margins(
        &self,
        row: usize,
        spans: &[Span<'t>],
        own_borders: &[Sides<Option<Border>>],
    ) -> (Length, Length) {
        let spacing = self.spacing().is_some();
        let table_bottom = self.row_borders(row).bottom;
        let border_room = |side: Option<Border>, space: Length| {
            if spacing {
                width(side)
            } else {
                line_room(side).max(space)
            }
        };
        let (mut max_top_b, mut max_bot_b) = (Length::ZERO, Length::ZERO);
        let (mut need_top, mut need_bot) = (Length::ZERO, Length::ZERO);
        for (span, borders) in spans.iter().zip(own_borders) {
            let own = self.own_sides(row, *span);
            let bottom = own
                .bottom
                .filter(|side| *side != Side::None)
                .or(table_bottom)
                .and_then(Side::line)
                .map(|border| self.table_rules.table_border(border));
            let top_b = border_room(borders.top, side_space(own.top));
            let bot_b = border_room(bottom, side_space(own.bottom));
            let m = self.own_margins(row, span.cell);
            max_top_b = max_top_b.max(top_b);
            max_bot_b = max_bot_b.max(bot_b);
            need_top = need_top.max(top_b + m.top);
            need_bot = need_bot.max(bot_b + m.bottom);
        }
        (
            need_top.saturating_sub(max_top_b),
            need_bot.saturating_sub(max_bot_b),
        )
    }

    /// The margins of a cell: its own left and right margins, and the row's effective top and
    /// bottom margins `largest` ([`TableGrid::largest_margins`]).
    fn margins(&self, row: usize, cell: &Cell, (top, bottom): (Length, Length)) -> Sides<Length> {
        let own = self.own_margins(row, cell);
        Sides { top, bottom, ..own }
    }

    /// The borders that a cell sets or takes from the table: the outer borders at the table
    /// edge, at the page's edges `edges` and, as the target's quirk `RowEndBorders` says, on the
    /// outer sides of the row's first and last cell, and the inside borders elsewhere. A cell at
    /// the top of a page below no row of a table whose own outline opens each page's part there
    /// (`page_part_lines`) takes the inside border on top: the table's top line lies above it.
    /// The style regions that format the cell give it their lines first, as the target's quirk
    /// `StyleRegionBorders` says.
    fn own_borders(&self, row: usize, span: Span, edges: PageEdges) -> Sides<Option<Border>> {
        let table = &self.row_borders(row);
        let own = self.own_sides(row, span);
        let (first_cell, last_cell) = self.row_end_sides(row, span);
        let last_row = row + 1 >= self.table.rows.len() || edges.foot;
        // A side of the empty `none` gives way to the table's line, over the line of a region.
        let pick = |own: Option<Side>, outer: bool, edge: Option<Side>, inside: Option<Side>| {
            own.filter(|side| *side != Side::None)
                .or(if outer { edge } else { inside })
                .and_then(Side::line)
                .map(|border| self.table_rules.table_border(border))
        };
        Sides {
            top: pick(
                own.top,
                row == 0 || (edges.above == Above::Nothing && self.page_part_lines(row).is_none()),
                table.top,
                table.inside_h,
            ),
            left: pick(own.left, first_cell, table.left, table.inside_v),
            bottom: pick(own.bottom, last_row, table.bottom, table.inside_h),
            right: pick(own.right, last_cell, table.right, table.inside_v),
        }
    }

    /// The sides that the cell of `span` in row `row` sets: those of the style regions that
    /// format it, as the target's quirk `StyleRegionBorders` gives them, with its own over them.
    fn own_sides(&self, row: usize, span: Span) -> TableBorders {
        let mut own = TableBorders::default();
        for region in self.regions(row, span) {
            if let Some(style) = self.style.region(region) {
                let blocks = || self.block_sides(region, &style.borders, row, span);
                match self.table_rules.block_sides(blocks) {
                    Some(sides) => own.apply(&sides),
                    None => own.apply(&style.borders),
                }
            }
        }
        own.apply(&span.cell.borders);
        own
    }

    /// The spaces of the top and the bottom side of the cell of `span` in row `row` that are
    /// `none` and name one ([`Side::Spaced`]).
    fn own_spaces(&self, row: usize, span: Span) -> (Length, Length) {
        let own = self.own_sides(row, span);
        (side_space(own.top), side_space(own.bottom))
    }

    /// The side lines that the style region `region`, whose borders are `lines`, gives the cell
    /// of `span` in row `row` as one block of its cells: on each side, the region's line of
    /// that side where the cell across it is not in the region or there is none, else the
    /// region's line between rows or between columns.
    fn block_sides(
        &self,
        region: Region,
        lines: &TableBorders,
        row: usize,
        span: Span,
    ) -> TableBorders {
        let spans = self.spans(row);
        let index = spans.iter().position(|other| other.first == span.first);
        let beside = |step: fn(usize) -> Option<usize>| {
            index
                .and_then(step)
                .and_then(|i| spans.get(i))
                .is_some_and(|other| self.regions(row, *other).contains(&region))
        };
        let across = |other: Option<usize>| {
            other.is_some_and(|other| {
                self.span_at(other, span.first)
                    .is_some_and(|cell| self.regions(other, cell).contains(&region))
            })
        };
        let pick = |within: bool, side: Option<Side>, between: Option<Side>| {
            if within { between } else { side }
        };
        TableBorders {
            top: pick(across(row.checked_sub(1)), lines.top, lines.inside_h),
            left: pick(beside(|i| i.checked_sub(1)), lines.left, lines.inside_v),
            bottom: pick(across(Some(row + 1)), lines.bottom, lines.inside_h),
            right: pick(beside(|i| i.checked_add(1)), lines.right, lines.inside_v),
            ..*lines
        }
    }

    /// Whether the cell of `span` in row `row` takes the table's outer left and outer right
    /// border: at the grid's first and last column, and under `RowEndBorders::RowEnds` also as
    /// the row's first and last cell.
    fn row_end_sides(&self, row: usize, span: Span) -> (bool, bool) {
        let (first, last) = (span.first == 0, span.end >= self.columns);
        let ends = || {
            let cells = self.spans(row);
            (
                first || cells.first().is_some_and(|cell| cell.first == span.first),
                last || cells.last().is_some_and(|cell| cell.end == span.end),
            )
        };
        self.table_rules
            .row_end_cells(ends)
            .unwrap_or((first, last))
    }

    /// Whether header rows of the table stand above `row`, and so repeat above it at the top of
    /// a new page.
    pub(super) fn has_headers_above(&self, row: usize) -> bool {
        self.headers.min(row) > 0
    }

    /// The table's cell spacing, when it has one.
    pub(super) const fn spacing(&self) -> Option<Length> {
        self.props.cell_spacing
    }

    /// The table's own top and bottom lines with which each page's part of a table with cell
    /// spacing opens and closes at a page break, where the target draws them there
    /// (`TableRules::page_part_lines`), for row `row`. `None` for a table without cell spacing
    /// and where the target draws the table's outline around the whole table only.
    pub(super) fn page_part_lines(&self, row: usize) -> Option<(Option<Border>, Option<Border>)> {
        self.spacing()?;
        let outline = self.outline(row);
        self.table_rules
            .page_part_lines((outline.top, outline.bottom))
    }

    /// The table's own line that a table with cell spacing draws above row `row`, which meets
    /// `above` on its page: the table's top line above its first row, and the line that opens a
    /// part of the table at the top of a page below no row of the table (`page_part_lines`).
    pub(super) fn opening_line(&self, row: usize, above: Above) -> Option<Border> {
        if row == 0 {
            self.outline(row).top
        } else if above == Above::Nothing {
            self.page_part_lines(row).and_then(|(top, _)| top)
        } else {
            None
        }
    }

    /// The width of the table's own line that closes the table below row `row`: that of its
    /// bottom line in the last row, and zero in the other rows.
    fn closing_width(&self, row: usize) -> Length {
        if row + 1 == self.table.rows.len() {
            width(self.outline(row).bottom)
        } else {
            Length::ZERO
        }
    }

    /// The lines of the table's own outline in a row, for a table with cell spacing.
    pub(super) fn outline(&self, row: usize) -> Sides<Option<Border>> {
        let borders = self.row_borders(row);
        let line = |side: Option<Side>| {
            side.and_then(Side::line)
                .map(|border| self.table_rules.table_border(border))
        };
        Sides {
            top: line(borders.top),
            left: line(borders.left),
            bottom: line(borders.bottom),
            right: line(borders.right),
        }
    }
}

/// The outer left and right room adjustments of a table's first and last cells for `rules`:
/// from mode 15 on, minus half the outer borders so borders sit inside the text column; before
/// mode 15, plus the outer cell margins so the cells' text reaches the text column's edges.
fn outer_room_edges(first: &Slot, last: &Slot, rules: ModeRules) -> (Length, Length) {
    if rules.aligns_table_edge() {
        (
            -width(first.borders.left).div_toward_zero(2),
            -width(last.borders.right).div_toward_zero(2),
        )
    } else {
        (first.margins.left, last.margins.right)
    }
}
