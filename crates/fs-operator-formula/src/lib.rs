//! The formula engine of the data program: one formula text, calculated over a read-only source of cells, to one value or one named refusal.
//!
//! Pattern: Adapter over a foreign engine – `formualizer-eval` is used only through its `Interpreter`, over a context of ours (the cell source, the
//! budgets and the cycle check are ours); its `Engine` and `Workbook` are never used, so the source stays the one truth and the engine holds no copy.
//!
//! Written with AI help (Claude Sonnet 5.5).

#![forbid(unsafe_code)]

mod cells;
mod context;
mod evaluate;
mod limits;
mod refusal;
mod resolve;

pub use cells::{CellValue, Cells, Clock};
pub use evaluate::{Value, evaluate};
pub use limits::Limits;
pub use refusal::Refusal;
