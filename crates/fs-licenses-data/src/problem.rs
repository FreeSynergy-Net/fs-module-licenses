//! Why licence data is refused.
//!
//! Pattern: Value Object - a closed list with a stable kebab word each.

/// Why a text is no licence data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataProblem {
    /// The text is longer than the bound.
    TooLong,
    /// The text is not the JSON of an SPDX list (the key `licenses` or `exceptions` is missing or has another shape).
    NotAList,
    /// An id that is empty, too long or has a character outside `A-Za-z0-9.+-`.
    BadId,
    /// More ids than the bound.
    TooMany,
}

impl DataProblem {
    /// The stable word of the fault.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::TooLong => "licence-data-too-long",
            Self::NotAList => "licence-data-not-a-list",
            Self::BadId => "licence-data-bad-id",
            Self::TooMany => "licence-data-too-many",
        }
    }
}

impl std::fmt::Display for DataProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.word())
    }
}

impl std::error::Error for DataProblem {}

/// An SPDX id as the list writes it: 1 to 128 characters of `A-Za-z0-9.+-`.
pub(crate) fn id_fine(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-'))
}
