//! The entry: one formula text to one value or one named refusal.
//!
//! Pattern: Facade – the whole calculation is one function; the context, the budgets and the foreign engine stay behind it.

use formualizer_common::{ExcelErrorKind, LiteralValue};

use crate::context::Context;
use crate::{Cells, Clock, Limits, Refusal};

/// The value of a calculation.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number.
    Number(f64),
    /// A text.
    Text(String),
    /// A truth value.
    Bool(bool),
    /// Nothing (a formula that points at an empty cell).
    Empty,
}

const fn refusal_of(kind: ExcelErrorKind) -> Refusal {
    match kind {
        ExcelErrorKind::Ref => Refusal::Reference,
        ExcelErrorKind::Div => Refusal::DivideByZero,
        ExcelErrorKind::Value => Refusal::Value,
        ExcelErrorKind::Name => Refusal::Name,
        ExcelErrorKind::Na => Refusal::NotAvailable,
        ExcelErrorKind::Num => Refusal::Number,
        ExcelErrorKind::Circ => Refusal::Cycle,
        _ => Refusal::Unsupported,
    }
}

/// Calculates `formula` (`OpenFormula` text, with the leading `=`) on `sheet`, reading only what `cells` shows, inside the budgets of `limits`.
///
/// # Errors
///
/// A [`Refusal`]: a budget is spent (a formula text, the depth, the cells read, the time), the text is not a formula, a formula reads itself, or the
/// engine answers with a spreadsheet error (reference, divide by zero, value, name, not available, number).
pub fn evaluate(
    formula: &str,
    sheet: &str,
    cells: &dyn Cells,
    clock: &dyn Clock,
    limits: Limits,
) -> Result<Value, Refusal> {
    let context = Context::new(cells, clock, limits);
    let result = context.calculate(formula, sheet, true);
    if let Some(stopped) = context.stopped() {
        return Err(stopped);
    }
    match result {
        #[allow(clippy::cast_precision_loss)]
        // an integer result above 2^53 loses its last digits: spreadsheet numbers are doubles
        LiteralValue::Int(n) => Ok(Value::Number(n as f64)),
        LiteralValue::Number(n) => Ok(Value::Number(n)),
        LiteralValue::Text(t) => Ok(Value::Text(t)),
        LiteralValue::Boolean(b) => Ok(Value::Bool(b)),
        LiteralValue::Empty => Ok(Value::Empty),
        LiteralValue::Error(e) => Err(refusal_of(e.kind)),
        LiteralValue::Array(_) => Err(Refusal::NotScalar),
        _ => Err(Refusal::Unsupported),
    }
}
