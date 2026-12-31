//! The budgets of one calculation.
//!
//! Pattern: Value object – plain numbers the caller takes from its settings profile; there is no default here, the caller says every number.

/// What one calculation may spend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The longest formula text, in bytes (every formula cell counts too).
    pub formula_bytes: usize,
    /// How deep one formula cell may read another formula cell.
    pub depth: u32,
    /// How many cells one calculation may read, ranges counted from their coordinates before they are read.
    pub cells: u64,
    /// How many milliseconds one calculation may take.
    pub millis: u64,
}
