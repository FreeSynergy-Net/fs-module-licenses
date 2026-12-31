//! The writer: a checked [`Layout`] to its one canonical text.
//!
//! Pattern: Canonical writer – only a checked value goes in; every key stands in one fixed order, modules and frontends in the order the value holds
//! them, one blank line between tables, one final newline, no comment and no time, so the same value always gives the same bytes and the reader
//! reads them back to an equal value.

use std::fmt::Write as _;

use fs_core_value::CheckedName;

use crate::LayoutFault;
use crate::layout::{FORMAT, Layout, TEXT_MOST};

/// A TOML basic string. The checked values hold no quote, backslash or control character; the escapes make the writer safe on its own anyway.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Writes the canonical text of a layout.
///
/// # Errors
///
/// [`LayoutFault::TooLong`]: the text would be longer than the reader takes (`TEXT_MOST`), so it could not be read back.
pub fn write_layout(layout: &Layout) -> Result<String, LayoutFault> {
    let mut out = String::new();
    let _ = write!(
        out,
        "[layout]\nformat = {FORMAT}\nname = {}\nprogram = {}\nversion = {}\nhost = {}\n",
        quoted(layout.name()),
        quoted(layout.program().as_str()),
        quoted(&layout.version().to_string()),
        quoted(layout.host()),
    );
    for need in layout.modules() {
        let _ = write!(
            out,
            "\n[[module]]\nname = {}\nrequires = {}\n",
            quoted(need.name.as_str()),
            quoted(&need.requires.to_string()),
        );
    }
    for frontend in layout.frontends() {
        let _ = write!(
            out,
            "\n[[file]]\nrole = \"exchange\"\nfrontend = {}\npath = {}\ncovers = {}\n",
            quoted(frontend.id.as_str()),
            quoted(&frontend.path),
            quoted(&frontend.covers),
        );
    }
    if out.len() > TEXT_MOST {
        return Err(LayoutFault::TooLong);
    }
    Ok(out)
}
