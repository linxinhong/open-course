//! MCP tool layer — the logic center of opencourse.
//!
//! Tools come in two kinds:
//!
//! - **Read tools** snapshot the course document and return data.
//! - **Write tools** take `&self`, validate their arguments, and return
//!   `OkWithCommand(result, command)`; the caller applies the command via
//!   the document's `apply` entry point. A bad argument never leaves a
//!   half-mutated document (workspace `CLAUDE.md` invariant 2).
//!
//! The total tool count is pinned by an exact-assertion test.

pub mod course_tools;

pub use oc_format::Container;
pub use oc_format::FormatError;
pub use oc_generate::provider::{OpenAiCompatibleConfig, OpenAiCompatibleProvider};

#[cfg(test)]
mod course_tools_tests;
