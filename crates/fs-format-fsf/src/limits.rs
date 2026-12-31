//! The bounds of one reading.
//!
//! Pattern: Value object – fixed ceilings of the crate; a caller may only lower them (a larger number is cut down to the ceiling).

/// The most bytes of the header (the text before the first table): 64 KiB.
pub const HEADER_MOST: usize = 64 * 1024;
/// The most bytes of the body (the text from the first table on): 1 MiB.
pub const BODY_MOST: usize = 1024 * 1024;

/// The bounds a caller asks for; each is cut down to its ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// The most bytes of the header.
    pub header: usize,
    /// The most bytes of the body.
    pub body: usize,
}

impl Limits {
    /// The ceilings of the crate.
    pub const CEILING: Self = Self {
        header: HEADER_MOST,
        body: BODY_MOST,
    };

    /// The bounds, each no higher than its ceiling.
    #[must_use]
    pub fn clamped(self) -> Self {
        Self {
            header: self.header.min(HEADER_MOST),
            body: self.body.min(BODY_MOST),
        }
    }
}
