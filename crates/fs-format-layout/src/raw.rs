//! The shape of the text as the TOML reader gives it: plain strings and numbers, every unknown key refused.
//!
//! Pattern: Data transfer object – only the grammar of the text; the checks and the checked names are in `check.rs` and `lib.rs`.

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Raw {
    pub layout: RawLayout,
    #[serde(default)]
    pub module: Vec<RawModule>,
    #[serde(default)]
    pub file: Vec<RawFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawLayout {
    pub format: i64,
    pub name: String,
    pub program: String,
    pub version: String,
    pub host: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawModule {
    pub name: String,
    pub requires: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawFile {
    pub role: String,
    pub frontend: String,
    pub path: String,
    pub covers: String,
}
