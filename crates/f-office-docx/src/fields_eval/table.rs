//! Table-level formula evaluator with topological dependency resolution and cycle detection.

use std::collections::HashMap;

use super::decimal::FormulaDecimal;
use super::formula::{
    BookmarkContext, CellAddr, CellRangeSpec, Direction, FormulaContext, FormulaError,
    FormulaResult, evaluate_formula,
};
use crate::configuration::NumberSeparators;
use crate::params::MAX_FORMULA_RANGE_CELLS;

/// One cell of a Word table passed to [`evaluate_table_formulas`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TableFormulaCell {
    /// Plain visible text of the cell (used when `formula` is `None`).
    pub text: String,
    /// Optional Word `=` formula instruction string contained in the cell.
    pub formula: Option<String>,
}

impl TableFormulaCell {
    /// Creates a plain text cell.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            formula: None,
        }
    }

    /// Creates a formula cell with instruction `formula` (e.g. `"=SUM(ABOVE)"`).
    #[must_use]
    pub fn formula(formula: impl Into<String>) -> Self {
        Self {
            text: String::new(),
            formula: Some(formula.into()),
        }
    }
}

/// Rectangular or ragged table grid of [`TableFormulaCell`]s.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TableFormulaGrid {
    /// Table rows in top-to-bottom order.
    pub rows: Vec<Vec<TableFormulaCell>>,
}

impl TableFormulaGrid {
    /// Creates a grid from rows of cells.
    #[must_use]
    pub fn new(rows: Vec<Vec<TableFormulaCell>>) -> Self {
        Self { rows }
    }

    /// Returns the cell at `addr`, if in bounds.
    #[must_use]
    pub fn get(&self, addr: CellAddr) -> Option<&TableFormulaCell> {
        self.rows.get(addr.row)?.get(addr.col)
    }

    /// Maximum column count across all rows.
    #[must_use]
    pub fn max_cols(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }
}

/// Results of evaluating every formula cell in a [`TableFormulaGrid`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TableFormulaEvaluation {
    /// Evaluation result for each formula cell coordinate.
    pub results: HashMap<CellAddr, Result<FormulaResult, FormulaError>>,
    /// Coordinates of formula cells that triggered [`FormulaError::Cycle`].
    pub cycles: Vec<CellAddr>,
}

/// Evaluates all formula cells in `grid` in topological dependency order, detecting cycles.
#[must_use]
pub fn evaluate_table_formulas(
    grid: &TableFormulaGrid,
    bookmarks: &BookmarkContext,
    separators: NumberSeparators,
) -> TableFormulaEvaluation {
    let mut engine = TableEngine {
        grid,
        bookmarks,
        separators,
        states: HashMap::new(),
    };
    let mut eval = TableFormulaEvaluation::default();
    for (row_idx, row) in grid.rows.iter().enumerate() {
        for (col_idx, cell) in row.iter().enumerate() {
            if cell.formula.is_some() {
                let addr = CellAddr {
                    row: row_idx,
                    col: col_idx,
                };
                let res = engine.eval_cell(addr);
                if matches!(res, Err(FormulaError::Cycle)) {
                    eval.cycles.push(addr);
                }
                eval.results.insert(addr, res);
            }
        }
    }
    eval
}

#[derive(Clone, Debug)]
enum CellState {
    Visiting,
    Done(Result<FormulaResult, FormulaError>),
}

struct TableEngine<'a> {
    grid: &'a TableFormulaGrid,
    bookmarks: &'a BookmarkContext,
    separators: NumberSeparators,
    states: HashMap<CellAddr, CellState>,
}

enum CellStep {
    NeedDep(CellAddr),
    Done(Result<FormulaResult, FormulaError>),
}

impl TableEngine<'_> {
    /// Evaluates `root` iteratively with an explicit dependency stack (no call-stack recursion),
    /// capping chain depth at `MAX_FORMULA_RANGE_CELLS`.
    fn eval_cell(&mut self, root: CellAddr) -> Result<FormulaResult, FormulaError> {
        let mut stack = vec![root];
        while let Some(&addr) = stack.last() {
            if matches!(self.states.get(&addr), Some(CellState::Done(_))) {
                stack.pop();
                continue;
            }
            match self.step_cell(addr) {
                CellStep::NeedDep(_) if stack.len() >= MAX_FORMULA_RANGE_CELLS => {
                    self.states
                        .insert(addr, CellState::Done(Err(FormulaError::DepthLimit)));
                    stack.pop();
                }
                CellStep::NeedDep(dep) => stack.push(dep),
                CellStep::Done(res) => {
                    self.states.insert(addr, CellState::Done(res));
                    stack.pop();
                }
            }
        }
        match self.states.get(&root) {
            Some(CellState::Done(res)) => res.clone(),
            _ => Err(FormulaError::InvalidReference),
        }
    }

    fn step_cell(&mut self, addr: CellAddr) -> CellStep {
        let Some(formula) = self.grid.get(addr).and_then(|cell| cell.formula.as_deref()) else {
            return CellStep::Done(Err(FormulaError::InvalidReference));
        };
        self.states.insert(addr, CellState::Visiting);
        let mut missing_dep = None;
        let res = {
            let mut ctx = CellCtx {
                engine: self,
                origin: addr,
                missing_dep: &mut missing_dep,
            };
            evaluate_formula(formula, &mut ctx, self.separators)
        };
        match missing_dep {
            Some(dep) => CellStep::NeedDep(dep),
            None => CellStep::Done(res),
        }
    }
}

struct CellCtx<'a, 'b> {
    engine: &'a TableEngine<'b>,
    origin: CellAddr,
    missing_dep: &'a mut Option<CellAddr>,
}

impl CellCtx<'_, '_> {
    fn resolve_cell_numeric(
        &mut self,
        addr: CellAddr,
    ) -> Result<Option<FormulaDecimal>, FormulaError> {
        let Some(cell) = self.engine.grid.get(addr) else {
            return Ok(None);
        };
        if cell.formula.is_some() {
            return match self.engine.states.get(&addr) {
                Some(CellState::Done(Ok(res))) => Ok(res.value),
                Some(CellState::Done(Err(FormulaError::Cycle)) | CellState::Visiting) => {
                    Err(FormulaError::Cycle)
                }
                Some(CellState::Done(Err(FormulaError::DepthLimit))) => {
                    Err(FormulaError::DepthLimit)
                }
                Some(CellState::Done(Err(_))) => Ok(None),
                None => {
                    *self.missing_dep = Some(addr);
                    Err(FormulaError::InvalidReference)
                }
            };
        }
        Ok(FormulaDecimal::parse_cell_value(
            &cell.text,
            self.engine.separators,
        ))
    }
}

impl FormulaContext for CellCtx<'_, '_> {
    fn bookmark(&self, name: &str) -> Option<FormulaDecimal> {
        self.engine.bookmarks.bookmark(name)
    }

    fn in_table(&self) -> bool {
        true
    }

    fn cell_value(&mut self, addr: CellAddr) -> Result<Option<FormulaDecimal>, FormulaError> {
        if addr == self.origin {
            return Err(FormulaError::Cycle);
        }
        self.resolve_cell_numeric(addr)
    }

    fn direction_values(
        &mut self,
        direction: Direction,
    ) -> Result<Vec<FormulaDecimal>, FormulaError> {
        let mut values = Vec::new();
        let mut cur = self.origin;
        for _ in 0..MAX_FORMULA_RANGE_CELLS {
            let next = match direction {
                Direction::Above => cur
                    .row
                    .checked_sub(1)
                    .map(|row| CellAddr { row, col: cur.col }),
                Direction::Below => {
                    let row = cur.row + 1;
                    (row < self.engine.grid.rows.len()).then_some(CellAddr { row, col: cur.col })
                }
                Direction::Left => cur
                    .col
                    .checked_sub(1)
                    .map(|col| CellAddr { row: cur.row, col }),
                Direction::Right => {
                    let row_len = self.engine.grid.rows.get(cur.row).map_or(0, Vec::len);
                    let col = cur.col + 1;
                    (col < row_len).then_some(CellAddr { row: cur.row, col })
                }
            };
            let Some(addr) = next else {
                break;
            };
            cur = addr;
            let Some(val) = self.resolve_cell_numeric(addr)? else {
                break;
            };
            values.push(val);
        }
        Ok(values)
    }

    fn range_values(&mut self, range: CellRangeSpec) -> Result<Vec<FormulaDecimal>, FormulaError> {
        let row_count = self.engine.grid.rows.len();
        let col_count = self.engine.grid.max_cols();
        if row_count == 0 || col_count == 0 {
            return Ok(Vec::new());
        }
        let (r_start, r_end, c_start, c_end) = match range {
            CellRangeSpec::Rect { start, end } => (
                start.row,
                end.row.min(row_count - 1),
                start.col,
                end.col.min(col_count - 1),
            ),
            CellRangeSpec::Cols { start, end } => (0, row_count - 1, start, end.min(col_count - 1)),
            CellRangeSpec::Rows { start, end } => (start, end.min(row_count - 1), 0, col_count - 1),
        };
        if r_start > r_end || c_start > c_end {
            return Ok(Vec::new());
        }
        let mut values = Vec::new();
        let mut visited = 0usize;
        for row in r_start..=r_end {
            for col in c_start..=c_end {
                visited += 1;
                if visited > MAX_FORMULA_RANGE_CELLS {
                    return Err(FormulaError::NodeLimit);
                }
                let addr = CellAddr { row, col };
                if addr == self.origin {
                    return Err(FormulaError::Cycle);
                }
                if let Some(val) = self.resolve_cell_numeric(addr)? {
                    values.push(val);
                }
            }
        }
        Ok(values)
    }
}
