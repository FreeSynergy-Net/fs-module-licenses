//! The named refusals of a calculation.
//!
//! Pattern: Closed set of words – each refusal has one stable word; the spreadsheet error marks (#REF!, #DIV/0!, ...) are shown from the word by the
//! caller's texts, not here.

/// Why a calculation gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The formula text is longer than the budget.
    TooLong,
    /// The formula text is not a formula.
    NotParsed,
    /// Formula cells read formula cells deeper than the budget.
    TooDeep,
    /// More cells would be read than the budget (counted before the read).
    TooManyCells,
    /// The time budget is spent.
    TooSlow,
    /// A formula reads itself, directly or through other formula cells.
    Cycle,
    /// A reference points to a cell that is not visible or not there (#REF!).
    Reference,
    /// A division by zero (#DIV/0!).
    DivideByZero,
    /// A value of the wrong kind (#VALUE!).
    Value,
    /// An unknown function or name (#NAME?).
    Name,
    /// A value is not available (#N/A).
    NotAvailable,
    /// A number out of range (#NUM!).
    Number,
    /// The result is a list or table, not one value.
    NotScalar,
    /// Something the engine here does not do (external links, tables, names, 3D references).
    Unsupported,
}

impl Refusal {
    /// The stable word of the refusal.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::TooLong => "formula-too-long",
            Self::NotParsed => "formula-not-parsed",
            Self::TooDeep => "formula-too-deep",
            Self::TooManyCells => "formula-cells-over-budget",
            Self::TooSlow => "formula-time-over-budget",
            Self::Cycle => "formula-cycle",
            Self::Reference => "formula-reference",
            Self::DivideByZero => "formula-divide-by-zero",
            Self::Value => "formula-value",
            Self::Name => "formula-name",
            Self::NotAvailable => "formula-not-available",
            Self::Number => "formula-number",
            Self::NotScalar => "formula-not-scalar",
            Self::Unsupported => "formula-unsupported",
        }
    }
}
