//! The checked layout and its parts.
//!
//! Pattern: Value object – plain checked data with read-only accessors; only the reader builds it.

use fs_core_command::FrontendName;
use fs_core_value::{ModuleName, ProgramName};
use semver::{Version, VersionReq};

/// The format number this reader reads.
pub const FORMAT: u32 = 3;
/// The longest text the reader takes (bytes); a longer text is refused before it is parsed.
pub const TEXT_MOST: usize = 64 * 1024;
/// The most modules and the most frontends a layout names.
pub const ENTRIES_MOST: usize = 64;

/// A module the program needs and the range of its contract version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleNeed {
    /// The module.
    pub name: ModuleName,
    /// The versions of the module the program works with.
    pub requires: VersionReq,
}

/// A frontend the package carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutFrontend {
    /// The frontend.
    pub id: FrontendName,
    /// Its description file, a relative path inside the package.
    pub path: String,
    /// What it covers: `all`, or entries joined by commas.
    pub covers: String,
}

/// A checked layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub(crate) name: String,
    pub(crate) program: ProgramName,
    pub(crate) version: Version,
    pub(crate) host: String,
    pub(crate) modules: Vec<ModuleNeed>,
    pub(crate) frontends: Vec<LayoutFrontend>,
}

impl Layout {
    /// The format number (always [`FORMAT`]: other formats are refused).
    #[must_use]
    pub const fn format(&self) -> u32 {
        FORMAT
    }
    /// The name of the layout of the package.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }
    /// The program.
    #[must_use]
    pub const fn program(&self) -> &ProgramName {
        &self.program
    }
    /// The version of the program.
    #[must_use]
    pub const fn version(&self) -> &Version {
        &self.version
    }
    /// The host: a plain binary name (lowercase kebab, no slash, no dot-dot).
    #[must_use]
    pub fn host(&self) -> &str {
        &self.host
    }
    /// The modules the program needs, in the order written.
    #[must_use]
    pub fn modules(&self) -> &[ModuleNeed] {
        &self.modules
    }
    /// The frontends, in the order written; the first one starts.
    #[must_use]
    pub fn frontends(&self) -> &[LayoutFrontend] {
        &self.frontends
    }
}
