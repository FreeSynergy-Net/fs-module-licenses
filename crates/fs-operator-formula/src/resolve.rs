//! The traits the foreign `Interpreter` asks of its context, answered from our [`Context`].
//!
//! Pattern: Port adapter – every reference the engine meets comes here; a single cell and a range both go through `resolve_range_view`, the range
//! after its cells were counted from the coordinates, and the functions of the engine are given out except the refused ones.

use std::sync::Arc;

use formualizer_common::{DateSystem, ExcelError, ExcelErrorKind, LiteralValue};
use formualizer_eval::engine::range_view::RangeView;
use formualizer_eval::function::Function;
use formualizer_eval::traits::{
    EvaluationContext, FunctionProvider, NamedRangeResolver, Range, RangeResolver,
    ReferenceResolver, Resolver, SourceResolver, Table, TableResolver,
};
use formualizer_parse::parser::{ReferenceType, TableReference};

use crate::Refusal;
use crate::context::{Context, error};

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
