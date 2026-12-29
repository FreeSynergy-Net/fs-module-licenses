//! The licence data a licence check needs, as plain sets: no file is read here, the host hands the text.
//!
//! Pattern: Facade - this file only declares modules and re-exports.

#![warn(clippy::pedantic)]

mod allowed;
mod known;
mod problem;

pub use allowed::{RELEASE_POLICY, allowed_ids};
pub use known::{KnownIds, known_ids};
pub use problem::DataProblem;
