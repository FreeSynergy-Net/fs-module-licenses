//! The frontend file, format `fsf/1`: the header of one frontend (its name, title, the engine it runs in, what it extends, its style) read to one
//! checked value. The file is TOML; the header is its top-level plain keys, the body (every table after them) belongs to the forms reader and is only
//! checked to be TOML inside a bound. The program file (`fsp/1`) names a frontend and says whether it starts; the engine is named HERE (A1 row 15212).
//!
//! Pattern: Strict reader – parse as TOML, read the closed header keys, check every value, refuse the first fault as a stable word with its place;
//! nothing is repaired, no file or path is touched, the bounds are ceilings of the crate that a caller may only lower.
//!
//! Written with AI help (Claude Sonnet 5.5).

#![forbid(unsafe_code)]

mod fault;
mod header;
mod limits;
mod read;

pub use fault::{Fault, FsfError};
pub use header::{FORMAT, FrontendHeader};
pub use limits::{BODY_MOST, HEADER_MOST, Limits};
pub use read::{parse_frontend, parse_frontend_with};
