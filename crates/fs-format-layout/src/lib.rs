//! The install layout of a program, format 3: the text a package carries that names the program, its version, the host binary, the modules it needs
//! (each with a version range) and its frontends (the first is the one that starts), read to one checked value ([`parse_layout`]) and written back in its one canonical text ([`write_layout`]).
//!
//! Pattern: Strict reader – the text is parsed as TOML, read into a closed shape (an unknown key refuses the whole text), then every value is
//! checked and nothing is repaired; the first fault is returned as a stable word ([`LayoutFault::word`]). No file or path is touched here.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod check;
mod fault;
mod layout;
mod raw;
mod read;
mod write;

pub use check::{COVERS_MOST, HOST_MOST, PATH_MOST, REQUIRES_MOST};
pub use fault::LayoutFault;

pub use layout::{ENTRIES_MOST, FORMAT, Layout, LayoutFrontend, ModuleNeed, TEXT_MOST};
pub use read::parse_layout;
pub use write::write_layout;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod write_tests;
