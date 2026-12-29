//! The licenses module is its sheet (`commands.toml`): the kinds `license-use`, `license-policy`, `license-note`. This crate holds only the rows
//! that run the sheet on the host of the kit (`tests/sheet.rs`); it has no logic.
//!
//! Pattern: Facade - the sheet is data, the tests are its proof.

#![warn(clippy::pedantic)]
