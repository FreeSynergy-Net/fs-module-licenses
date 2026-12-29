//! The allowed ids of a policy: a plain list, one SPDX id per line.
//!
//! Pattern: Value Object + strict reader - `#` starts a comment, a blank line is nothing; every other line is one id; the list is bounded.

use std::collections::BTreeSet;

use crate::DataProblem;
use crate::problem::id_fine;

/// The most bytes of a policy text.
const TEXT_MOST: usize = 64 * 1024;
/// The most ids of a policy.
const IDS_MOST: usize = 512;

/// The starting policy for a release of our own repositories (data: `data/release-policy.txt`). It is only the starting list: the policy object of
/// the module (`license-policy`) of the person who releases is the truth, and it may be narrower.
pub const RELEASE_POLICY: &str = include_str!("../data/release-policy.txt");

/// The ids of a policy text.
///
/// # Errors
/// [`DataProblem::TooLong`], [`DataProblem::BadId`] for a line that is no SPDX id, [`DataProblem::TooMany`].
pub fn allowed_ids(text: &str) -> Result<BTreeSet<String>, DataProblem> {
    if text.len() > TEXT_MOST {
        return Err(DataProblem::TooLong);
    }
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or_default().trim();
        if line.is_empty() {
            continue;
        }
        if !id_fine(line) {
            return Err(DataProblem::BadId);
        }
        out.insert(line.to_owned());
        if out.len() > IDS_MOST {
            return Err(DataProblem::TooMany);
        }
    }
    Ok(out)
}
