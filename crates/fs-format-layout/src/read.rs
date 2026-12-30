//! The reader: text to a checked [`Layout`].
//!
//! Pattern: Strict reader – parse as TOML, read into the closed shape of `raw.rs`, check every value; the first fault is returned as a stable word.

use fs_core_command::FrontendName;
use fs_core_value::{CheckedName, ModuleName};

use crate::layout::{ENTRIES_MOST, FORMAT, Layout, LayoutFrontend, ModuleNeed, TEXT_MOST};
use crate::{LayoutFault, check, raw};

fn name<T: CheckedName>(text: &str) -> Result<T, LayoutFault> {
    T::parse(text).map_err(|_| LayoutFault::NameInvalid)
}

/// Reads a layout text of format 3.
///
/// # Errors
///
/// [`LayoutFault`]: the text is too long, not TOML, has a key the grammar does not know or lacks a required one, is of another format (1 and 2 are
/// `format-old`), or a name, a version, a range, the host, a path or `covers` is not a checked value, or a module or a frontend stands twice, or
/// no frontend is named.
pub fn parse_layout(text: &str) -> Result<Layout, LayoutFault> {
    if text.len() > TEXT_MOST {
        return Err(LayoutFault::TooLong);
    }
    let table: toml::Table = text.parse().map_err(|_| LayoutFault::NotToml)?;
    let raw: raw::Raw = table.try_into().map_err(|e: toml::de::Error| {
        if e.message().contains("missing field") {
            LayoutFault::KeyMissing
        } else {
            LayoutFault::KeyUnknown
        }
    })?;
    match u32::try_from(raw.layout.format) {
        Ok(FORMAT) => {}
        Ok(old) if old < FORMAT => return Err(LayoutFault::FormatOld),
        Ok(_) => return Err(LayoutFault::FormatNew),
        Err(_) => return Err(LayoutFault::FormatOld),
    }
    if raw.module.len() > ENTRIES_MOST || raw.file.len() > ENTRIES_MOST {
        return Err(LayoutFault::TooMany);
    }
    if raw.file.is_empty() {
        return Err(LayoutFault::NoFrontend);
    }
    let mut modules: Vec<ModuleNeed> = Vec::new();
    for module in &raw.module {
        let named: ModuleName = name(&module.name)?;
        if modules.iter().any(|m| m.name == named) {
            return Err(LayoutFault::ModuleTwice);
        }
        modules.push(ModuleNeed {
            name: named,
            requires: check::requires(&module.requires)?,
        });
    }
    let mut frontends: Vec<LayoutFrontend> = Vec::new();
    for file in &raw.file {
        if file.role != "exchange" {
            return Err(LayoutFault::RoleUnknown);
        }
        let id = FrontendName::parse(&file.frontend).map_err(|_| LayoutFault::NameInvalid)?;
        if frontends.iter().any(|f| f.id == id) {
            return Err(LayoutFault::FrontendTwice);
        }
        frontends.push(LayoutFrontend {
            id,
            path: check::path(&file.path)?,
            covers: check::covers(&file.covers)?,
        });
    }
    // the layout name is a checked kebab word too
    fs_core_value::check_kebab(&raw.layout.name).map_err(|_| LayoutFault::NameInvalid)?;
    Ok(Layout {
        name: raw.layout.name,
        program: name(&raw.layout.program)?,
        version: check::version(&raw.layout.version)?,
        host: check::host(&raw.layout.host)?,
        modules,
        frontends,
    })
}
