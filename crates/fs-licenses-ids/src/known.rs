//! The ids of the SPDX list: read from the two unchanged files `licenses.json` and `exceptions.json` of `fs-data-licenses`.
//!
//! Pattern: Value Object + strict reader - the text is bounded before it is read, an id is checked, nothing else of the file is kept.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::DataProblem;
use crate::problem::id_fine;

/// The most bytes of one list file (the list of 3.29.0 has about 200 KiB).
const FILE_MOST: usize = 4 * 1024 * 1024;
/// The most ids of one list.
const IDS_MOST: usize = 10_000;

/// The ids the SPDX list knows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownIds {
    /// The version of the list (`licenseListVersion`).
    pub version: String,
    /// The ids of the licences.
    pub licences: BTreeSet<String>,
    /// The ids of the exceptions (`WITH <exception>`).
    pub exceptions: BTreeSet<String>,
    /// The licence ids the list marks `isDeprecatedLicenseId` (a subset of `licences`; a check may refuse them).
    pub deprecated_licences: BTreeSet<String>,
    /// The exception ids the list marks `isDeprecatedLicenseId` (a subset of `exceptions`).
    pub deprecated_exceptions: BTreeSet<String>,
}

/// The ids of one list, and those of them that the list marks deprecated.
struct Listed {
    version: String,
    ids: BTreeSet<String>,
    deprecated: BTreeSet<String>,
}

fn ids(text: &str, list: &str, key: &str) -> Result<Listed, DataProblem> {
    if text.len() > FILE_MOST {
        return Err(DataProblem::TooLong);
    }
    let root: Value = serde_json::from_str(text).map_err(|_| DataProblem::NotAList)?;
    let version = root
        .get("licenseListVersion")
        .and_then(Value::as_str)
        .ok_or(DataProblem::NotAList)?
        .to_owned();
    let entries = root
        .get(list)
        .and_then(Value::as_array)
        .ok_or(DataProblem::NotAList)?;
    if entries.len() > IDS_MOST {
        return Err(DataProblem::TooMany);
    }
    let mut out = BTreeSet::new();
    let mut deprecated = BTreeSet::new();
    for entry in entries {
        let id = entry
            .get(key)
            .and_then(Value::as_str)
            .ok_or(DataProblem::NotAList)?;
        if !id_fine(id) {
            return Err(DataProblem::BadId);
        }
        // the flag is a boolean when it is there; any other value is no list
        match entry.get("isDeprecatedLicenseId") {
            None | Some(Value::Bool(false)) => {}
            Some(Value::Bool(true)) => {
                deprecated.insert(id.to_owned());
            }
            Some(_) => return Err(DataProblem::NotAList),
        }
        out.insert(id.to_owned());
    }
    Ok(Listed {
        version,
        ids: out,
        deprecated,
    })
}

/// The ids of the two files of the SPDX list.
///
/// # Errors
/// A [`DataProblem`] for a text that is too long, is no SPDX list, has a bad id or too many ids, or two files of different list versions
/// (`NotAList`).
pub fn known_ids(licenses_json: &str, exceptions_json: &str) -> Result<KnownIds, DataProblem> {
    let licences = ids(licenses_json, "licenses", "licenseId")?;
    let exceptions = ids(exceptions_json, "exceptions", "licenseExceptionId")?;
    if licences.version != exceptions.version {
        return Err(DataProblem::NotAList);
    }
    Ok(KnownIds {
        version: licences.version,
        licences: licences.ids,
        exceptions: exceptions.ids,
        deprecated_licences: licences.deprecated,
        deprecated_exceptions: exceptions.deprecated,
    })
}
