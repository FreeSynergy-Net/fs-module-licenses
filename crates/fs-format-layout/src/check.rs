//! The checks of the plain values of a layout: the host, a path, `covers`, a version range.
//!
//! Pattern: Specification – each function says what one kind of value looks like and refuses anything else; nothing is converted or repaired.

use fs_core_value::check_kebab;
use semver::{Version, VersionReq};

use crate::LayoutFault;

/// The longest host name, path and `covers` text, in bytes.
pub const HOST_MOST: usize = 64;
/// The longest path.
pub const PATH_MOST: usize = 128;
/// The longest `covers` text.
pub const COVERS_MOST: usize = 256;
/// The longest `requires` text.
pub const REQUIRES_MOST: usize = 128;

/// A plain binary name: a lowercase kebab word, so no slash, no dot, no `..`.
pub(crate) fn host(text: &str) -> Result<String, LayoutFault> {
    if text.len() > HOST_MOST || check_kebab(text).is_err() {
        return Err(LayoutFault::HostInvalid);
    }
    Ok(text.to_owned())
}

/// A relative path inside the package: segments of `a-z`, `0-9`, `-`, `_` and `.`, none empty, none `.` or `..`, no leading slash, no backslash.
pub(crate) fn path(text: &str) -> Result<String, LayoutFault> {
    let fine_segment = |s: &str| {
        !s.is_empty()
            && s != "."
            && s != ".."
            && s.bytes().all(|b| {
                b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_' | b'.')
            })
    };
    if text.is_empty() || text.len() > PATH_MOST || !text.split('/').all(fine_segment) {
        return Err(LayoutFault::PathInvalid);
    }
    Ok(text.to_owned())
}

/// `all`, or entries joined by commas (each a kebab word, none twice).
pub(crate) fn covers(text: &str) -> Result<String, LayoutFault> {
    if text.len() > COVERS_MOST {
        return Err(LayoutFault::CoversInvalid);
    }
    if text != "all" {
        let mut seen: Vec<&str> = Vec::new();
        for entry in text.split(',') {
            if check_kebab(entry).is_err() || seen.contains(&entry) {
                return Err(LayoutFault::CoversInvalid);
            }
            seen.push(entry);
        }
    }
    Ok(text.to_owned())
}

/// A semantic version.
pub(crate) fn version(text: &str) -> Result<Version, LayoutFault> {
    Version::parse(text).map_err(|_| LayoutFault::VersionInvalid)
}

/// A semantic version range.
pub(crate) fn requires(text: &str) -> Result<VersionReq, LayoutFault> {
    if text.len() > REQUIRES_MOST {
        return Err(LayoutFault::RequiresInvalid);
    }
    VersionReq::parse(text).map_err(|_| LayoutFault::RequiresInvalid)
}
