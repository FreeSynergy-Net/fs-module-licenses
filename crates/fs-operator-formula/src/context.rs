//! The evaluation context of ours: where the engine reads cells, counts its budgets and meets a cycle.
//!
//! Pattern: Port adapter – the foreign `Interpreter` asks this context for every reference; the context answers from the caller's `Cells`, counts the
//! cells BEFORE a range is read, keeps the visiting set of formula cells and remembers the first budget refusal. The state sits behind a `Mutex`
//! (the engine needs `Send + Sync`), never behind unsafe code.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use formualizer_common::{DateSystem, ExcelError, ExcelErrorKind, LiteralValue};
use formualizer_eval::engine::range_view::RangeView;
use formualizer_eval::function::Function;
use formualizer_eval::interpreter::Interpreter;
use formualizer_eval::traits::{
    EvaluationContext, FunctionProvider, NamedRangeResolver, Range, RangeResolver,
    ReferenceResolver, Resolver, SourceResolver, Table, TableResolver,
};
use formualizer_parse::parser::{ReferenceType, TableReference};

use crate::{CellValue, Cells, Clock, Limits, Refusal};

/// Functions that are refused as unknown: they read the ambient clock or random numbers (a clock and a seed are handed in later), or reach out.
const REFUSED_FUNCTIONS: [&str; 11] = [
    "NOW",
    "TODAY",
    "RAND",
    "RANDBETWEEN",
    "RANDARRAY",
    "WEBSERVICE",
    "FILTERXML",
    "RTD",
    "CALL",
    "REGISTER.ID",
    "HYPERLINK",
];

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

fn error(kind: ExcelErrorKind) -> ExcelError {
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
    fn stop(&self, why: Refusal) -> ExcelError {
        self.state().stopped.get_or_insert(why);
        error(ExcelErrorKind::Cancelled)
    }

    /// Counts `cells` against the budget (and looks at the clock) BEFORE they are read.
    fn charge(&self, cells: u64) -> Result<(), ExcelError> {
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
        let Ok(ast) = formualizer_parse::parser::parse(text) else {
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
    fn read_cell(&self, sheet: &str, row: u32, column: u32) -> Result<LiteralValue, ExcelError> {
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

impl ReferenceResolver for Context<'_> {
    fn resolve_cell_reference(
        &self,
        sheet: Option<&str>,
        row: u32,
        col: u32,
    ) -> Result<LiteralValue, ExcelError> {
        self.charge(1)?;
        self.read_cell(sheet.unwrap_or(""), row, col)
    }
}

impl RangeResolver for Context<'_> {
    fn resolve_range_reference(
        &self,
        _sheet: Option<&str>,
        _start_row: Option<u32>,
        _start_column: Option<u32>,
        _end_row: Option<u32>,
        _end_column: Option<u32>,
    ) -> Result<Box<dyn Range>, ExcelError> {
        // Ranges come through `resolve_range_view`, which counts first.
        Err(error(ExcelErrorKind::NImpl))
    }
}

impl NamedRangeResolver for Context<'_> {
    fn resolve_named_range_reference(
        &self,
        _name: &str,
    ) -> Result<Vec<Vec<LiteralValue>>, ExcelError> {
        Err(error(ExcelErrorKind::Name))
    }
}

impl TableResolver for Context<'_> {
    fn resolve_table_reference(
        &self,
        _table: &TableReference,
    ) -> Result<Box<dyn Table>, ExcelError> {
        Err(error(ExcelErrorKind::NImpl))
    }
}

impl FunctionProvider for Context<'_> {
    fn get_function(&self, namespace: &str, name: &str) -> Option<Arc<dyn Function>> {
        let (namespace, name) = (namespace.to_uppercase(), name.to_uppercase());
        if REFUSED_FUNCTIONS.contains(&name.as_str()) {
            return None;
        }
        formualizer_eval::function_registry::get(&namespace, &name)
    }
}

impl SourceResolver for Context<'_> {}

impl Resolver for Context<'_> {}

impl EvaluationContext for Context<'_> {
    fn resolve_range_view<'c>(
        &'c self,
        reference: &ReferenceType,
        current_sheet: &str,
    ) -> Result<RangeView<'c>, ExcelError> {
        let rows = match reference {
            ReferenceType::Cell {
                sheet, row, col, ..
            } => {
                self.charge(1)?;
                let sheet = sheet.as_deref().unwrap_or(current_sheet);
                vec![vec![
                    self.read_cell(sheet, *row, *col)
                        .unwrap_or_else(LiteralValue::Error),
                ]]
            }
            ReferenceType::Range {
                sheet,
                start_row,
                start_col,
                end_row,
                end_col,
                ..
            } => {
                let (Some(sr), Some(sc), Some(er), Some(ec)) =
                    (start_row, start_col, end_row, end_col)
                else {
                    return Err(self.stop(Refusal::TooManyCells));
                };
                let (sr, er) = (*sr.min(er), *sr.max(er));
                let (sc, ec) = (*sc.min(ec), *sc.max(ec));
                // counted from the coordinates, before one cell is read
                self.charge(u64::from(er - sr + 1).saturating_mul(u64::from(ec - sc + 1)))?;
                let sheet = sheet.as_deref().unwrap_or(current_sheet);
                (sr..=er)
                    .map(|r| {
                        (sc..=ec)
                            .map(|c| {
                                self.read_cell(sheet, r, c)
                                    .unwrap_or_else(LiteralValue::Error)
                            })
                            .collect()
                    })
                    .collect()
            }
            ReferenceType::NamedRange(_) => return Err(error(ExcelErrorKind::Name)),
            _ => return Err(error(ExcelErrorKind::NImpl)),
        };
        Ok(RangeView::from_owned_rows(rows, DateSystem::Excel1900))
    }
}
