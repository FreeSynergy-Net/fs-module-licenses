//! The checked header of a frontend file.
//!
//! Pattern: Value object – plain checked data with read-only accessors; only the reader builds it.

use fs_core_command::FrontendName;

/// The format key of the file.
pub const FORMAT: &str = "fsf/1";

/// The header of one frontend file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrontendHeader {
    pub(crate) name: FrontendName,
    pub(crate) title: String,
    pub(crate) engine: Option<String>,
    pub(crate) extends: Option<String>,
    pub(crate) style: Option<String>,
}

impl FrontendHeader {
    /// The frontend.
    #[must_use]
    pub const fn name(&self) -> &FrontendName {
        &self.name
    }

    /// The key of its title text.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The engine it runs in (a kebab name); `None` = the one engine of today, the starter decides.
    #[must_use]
    pub fn engine(&self) -> Option<&str> {
        self.engine.as_deref()
    }

    /// What it extends (a dotted name, `net.freesynergy.Calendars`), if it says.
    #[must_use]
    pub fn extends(&self) -> Option<&str> {
        self.extends.as_deref()
    }

    /// Its style, if it says.
    #[must_use]
    pub fn style(&self) -> Option<&str> {
        self.style.as_deref()
    }
}
