//! What the engine may see: the visible cells and the clock.
//!
//! Pattern: Port – the caller owns the data and the time; the engine reads through these two traits and keeps nothing.

/// The value of one visible cell.
#[derive(Clone, Debug, PartialEq)]
pub enum CellValue {
    /// A cell that is visible and holds nothing.
    Empty,
    /// A number.
    Number(f64),
    /// A text.
    Text(String),
    /// A truth value.
    Bool(bool),
    /// A formula (`OpenFormula` text, with `=`), calculated when it is read.
    Formula(String),
}

/// The read-only source of the cells; it hands over only what the person may see.
pub trait Cells: Send + Sync {
    /// The cell at `row`, `column` (both from 1) of `sheet`; `None` = not visible or not there: the engine answers it as an unknown reference.
    fn get(&self, sheet: &str, row: u32, column: u32) -> Option<CellValue>;
}

/// The clock of the time budget; handed in so the engine never reads an ambient clock.
pub trait Clock: Send + Sync {
    /// Milliseconds from any fixed start; only differences are used.
    fn now_millis(&self) -> u64;
}
