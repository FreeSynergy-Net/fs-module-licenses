//! The evaluation context of ours: where the engine reads cells, counts its budgets and meets a cycle.
//!
//! Pattern: Port adapter – the foreign `Interpreter` asks this context for every reference; the context answers from the caller's `Cells`, counts the
//! cells BEFORE a range is read, keeps the visiting set of formula cells and remembers the first budget refusal. The state sits behind a `Mutex`
//! (the engine needs `Send + Sync`), never behind unsafe code.

use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use formualizer_common::{ExcelError, ExcelErrorKind, LiteralValue};
use formualizer_eval::interpreter::Interpreter;

use crate::{CellValue, Cells, Clock, Limits, Refusal};

#[derive(Default)]
struct State {
    visiting: HashSet<(String, u32, u32)>,
    read: u64,
    depth: u32,
    stopped: Option<Refusal>,
}

pub(crate) struct Context<'a> {
    cells: &'a dyn Cells,
    clock: &'a dyn Clock,
    limits: Limits,
    started: u64,
    state: Mutex<State>,
}

pub(crate) fn error(kind: ExcelErrorKind) -> ExcelError {
    ExcelError::from(kind)
}

impl<'a> Context<'a> {
    pub(crate) fn new(cells: &'a dyn Cells, clock: &'a dyn Clock, limits: Limits) -> Self {
        Self {
            cells,
            clock,
            limits,
            started: clock.now_millis(),
            state: Mutex::new(State::default()),
        }
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The first budget refusal, if one was met.
    pub(crate) fn stopped(&self) -> Option<Refusal> {
        self.state().stopped
    }

    /// Remembers the first budget refusal and stops the engine's reading with an error.
    pub(crate) fn stop(&self, why: Refusal) -> ExcelError {
        self.state().stopped.get_or_insert(why);
        error(ExcelErrorKind::Cancelled)
    }

    /// Counts `cells` against the budget (and looks at the clock) BEFORE they are read.
    pub(crate) fn charge(&self, cells: u64) -> Result<(), ExcelError> {
        if self.state().stopped.is_some() {
            return Err(error(ExcelErrorKind::Cancelled));
        }
        if self.clock.now_millis().saturating_sub(self.started) > self.limits.millis {
            return Err(self.stop(Refusal::TooSlow));
        }
        let over = {
            let mut state = self.state();
            state.read = state.read.saturating_add(cells);
            state.read > self.limits.cells
        };
        if over {
            Err(self.stop(Refusal::TooManyCells))
        } else {
            Ok(())
        }
    }

    /// Calculates one formula text on `sheet`; a refusal of ours is in `stopped`, the rest is an error value.
    pub(crate) fn calculate(&self, text: &str, sheet: &str, top: bool) -> LiteralValue {
        if text.len() > self.limits.formula_bytes {
            return LiteralValue::Error(self.stop(Refusal::TooLong));
        }
        formualizer_eval::builtins::load_builtins();
        // the parser takes a text without `=` as a plain text value; a formula always starts with `=`
        let parsed = if text.starts_with('=') {
            formualizer_parse::parser::parse(text).ok()
        } else {
            None
        };
        let Some(ast) = parsed else {
            // a text that is no formula is a refusal at the top, a value error inside a formula cell
            return LiteralValue::Error(if top {
                self.stop(Refusal::NotParsed)
            } else {
                error(ExcelErrorKind::Value)
            });
        };
        match Interpreter::new(self, sheet).evaluate_ast(&ast) {
            Ok(value) => value.into_literal(),
            Err(e) => LiteralValue::Error(e),
        }
    }

    /// Reads one cell without counting (the caller has counted); a formula cell is calculated here, with the cycle and depth checks.
    pub(crate) fn read_cell(
        &self,
        sheet: &str,
        row: u32,
        column: u32,
    ) -> Result<LiteralValue, ExcelError> {
        let Some(cell) = self.cells.get(sheet, row, column) else {
            return Err(error(ExcelErrorKind::Ref));
        };
        match cell {
            CellValue::Empty => Ok(LiteralValue::Empty),
            CellValue::Number(n) => Ok(LiteralValue::Number(n)),
            CellValue::Text(t) => Ok(LiteralValue::Text(t)),
            CellValue::Bool(b) => Ok(LiteralValue::Boolean(b)),
            CellValue::Formula(text) => {
                let key = (sheet.to_owned(), row, column);
                {
                    let mut state = self.state();
                    if state.depth >= self.limits.depth {
                        drop(state);
                        return Err(self.stop(Refusal::TooDeep));
                    }
                    if !state.visiting.insert(key.clone()) {
                        return Err(error(ExcelErrorKind::Circ));
                    }
                    state.depth += 1;
                }
                let value = self.calculate(&text, sheet, false);
                {
                    let mut state = self.state();
                    state.depth -= 1;
                    state.visiting.remove(&key);
                }
                match value {
                    LiteralValue::Error(e) => Err(e),
                    other => Ok(other),
                }
            }
        }
    }
}
