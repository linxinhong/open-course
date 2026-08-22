//! MCP tool layer - the logic center of opencourse.
//!
//! Tools come in two kinds:
//!
//! - **Read tools** snapshot the course document and return data.
//! - **Write tools** take `&self`, validate their arguments, and return
//!   `OkWithCommand(result, command)`; the caller applies the command via
//!   the document's `apply` entry point. A bad argument never leaves a
//!   half-mutated document (workspace `AGENTS.md` invariant 2).
//!
//! The wire layer ([`wire`], [`server`], [`stdio`]) speaks the standard
//! MCP stdio protocol: newline-delimited JSON-RPC 2.0, initialize ->
//! tools/list -> tools/call, exactly the four M1 course tools, and typed
//! errors at both the protocol and tool level. Course business lives
//! behind [`server::CourseToolHandler`], implemented by the stdio file
//! host and by test fakes.
//!
//! The total tool count is pinned by an exact-assertion test.

pub mod course_tools;
pub mod host;
pub mod schemas;
pub mod server;
pub mod stdio;
pub mod wire;

pub use course_tools::{
    CourseGetRequest, CourseGetResult, CourseIssue, CourseOperation, CourseToolError, CourseTools,
    CourseValidation, M1_TOOL_NAMES,
};
pub use host::FileHost;
pub use oc_dsl::{Scene, Stage};
pub use oc_format::Container;
pub use oc_format::FormatError;
pub use schemas::{tool_descriptors, tool_names, ToolDescriptor};
pub use server::{
    CourseApplyOutcome, CourseApplyParams, CourseCreateOutcome, CourseCreateParams,
    CourseGetParams, CourseToolHandler, McpServer, Outcome, ToolCallFailure, PROTOCOL_VERSION,
};
pub use stdio::{serve, serve_stdio};
pub use wire::{
    classify, error_response, success_response, Incoming, WireError, INTERNAL_ERROR,
    INVALID_PARAMS, INVALID_REQUEST, METHOD_NOT_FOUND, PARSE_ERROR,
};

#[cfg(test)]
mod course_tools_tests;
