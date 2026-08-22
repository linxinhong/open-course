//! MCP server core: tool contract, injectable handler, and dispatch.
//!
//! The server owns protocol state only - which tools exist, how requests
//! map onto typed parameters, and how results render as MCP tool results.
//! All course business lives behind [`CourseToolHandler`]; the stdio file
//! host (M2-02) implements it by loading a target `.cr` and applying
//! commands, and tests inject fakes.
//!
//! Tool-level failures are reported in-band as MCP `isError` results with
//! structured content; protocol-level failures (unknown method/tool, bad
//! JSON, bad params) are JSON-RPC error responses. The server keeps
//! serving after every failure.

use oc_dsl::Stage;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use thiserror::Error;

use crate::course_tools::{CourseGetRequest, CourseGetResult, CourseOperation, CourseValidation};
use crate::schemas::{descriptor_to_json, tool_descriptors, tool_names};
use crate::wire::{self, Incoming, WireError};

/// MCP protocol revision this server speaks.
pub const PROTOCOL_VERSION: &str = "2025-06-18";

/// Server identity reported at initialize.
pub fn server_info() -> Value {
    json!({
        "name": "opencourse",
        "version": env!("CARGO_PKG_VERSION"),
    })
}

/// Arguments of `course_create`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CourseCreateParams {
    /// The course Stage document.
    pub stage: Stage,
}

/// Arguments of `course_get`: exactly one selector.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "selector", rename_all = "snake_case")]
pub enum CourseGetParams {
    /// Compact course summary.
    Outline,
    /// The full Stage document.
    Stage,
    /// The selected scenes by id.
    #[serde(rename_all = "camelCase")]
    Scenes {
        /// Ids of the scenes to fetch (at least one).
        scene_ids: Vec<String>,
    },
}

impl CourseGetParams {
    fn into_request(self) -> Result<CourseGetRequest, WireError> {
        match self {
            Self::Outline => Ok(CourseGetRequest::Outline),
            Self::Stage => Ok(CourseGetRequest::Stage),
            Self::Scenes { scene_ids } => {
                if scene_ids.is_empty() {
                    return Err(WireError::InvalidParams {
                        target: "course_get".into(),
                        message: "sceneIds must contain at least one id".into(),
                    });
                }
                Ok(CourseGetRequest::Scenes(scene_ids))
            }
        }
    }
}

/// Arguments of `course_apply`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CourseApplyParams {
    /// The all-or-nothing operation batch.
    pub operations: Vec<CourseOperation>,
}

/// Outcome of `course_create`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseCreateOutcome {
    /// Revision of the created course.
    pub revision: u64,
}

/// Outcome of `course_apply`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseApplyOutcome {
    /// Revision after the batch was applied.
    pub revision: u64,
    /// Ids of the scenes the batch touched, in batch order.
    pub affected_scene_ids: Vec<String>,
}

/// In-band tool failure: rendered as an MCP `isError` result so standard
/// clients receive structured issues instead of a dropped call.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("oc-mcp tool: {code}: {message}")]
pub struct ToolCallFailure {
    /// Stable machine-readable code (e.g. `"invalid_operations"`).
    pub code: String,
    /// Human-readable summary.
    pub message: String,
    /// Structured details (issues, paths), when available.
    pub details: Option<Value>,
}

impl ToolCallFailure {
    /// Serialize the failure for `structuredContent`.
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "code": self.code,
            "message": self.message,
        });
        if let Some(details) = &self.details {
            value["details"] = details.clone();
        }
        value
    }
}

/// Injectable course-tool backend. Implemented by the stdio file host
/// (M2-02) and by test fakes; the server never touches files itself.
pub trait CourseToolHandler {
    /// Create a course from a Stage document.
    fn course_create(&mut self, stage: Stage) -> Result<CourseCreateOutcome, ToolCallFailure>;

    /// Read the bound course via a selector.
    fn course_get(&mut self, request: CourseGetRequest)
        -> Result<CourseGetResult, ToolCallFailure>;

    /// Apply an all-or-nothing operations batch.
    fn course_apply(
        &mut self,
        operations: Vec<CourseOperation>,
    ) -> Result<CourseApplyOutcome, ToolCallFailure>;

    /// Validate the bound course.
    fn course_validate(&mut self) -> Result<CourseValidation, ToolCallFailure>;
}

/// What the stdio loop should do after one message.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The response line to write, if any.
    pub response: Option<Value>,
    /// Whether the server should stop after this message (shutdown).
    pub stop: bool,
}

impl Outcome {
    fn respond(response: Value) -> Self {
        Self {
            response: Some(response),
            stop: false,
        }
    }

    fn ignore() -> Self {
        Self {
            response: None,
            stop: false,
        }
    }

    fn stop(response: Value) -> Self {
        Self {
            response: Some(response),
            stop: true,
        }
    }
}

/// The MCP server: tool contract plus request dispatch.
#[derive(Debug, Clone)]
pub struct McpServer {
    tools: Vec<Value>,
}

impl Default for McpServer {
    fn default() -> Self {
        Self::new()
    }
}

impl McpServer {
    /// Build a server exposing exactly the four course tools.
    pub fn new() -> Self {
        Self {
            tools: tool_descriptors().iter().map(descriptor_to_json).collect(),
        }
    }

    /// The exact tool names this server exposes.
    pub fn tool_names(&self) -> Vec<&'static str> {
        tool_names()
    }

    /// Handle one decoded message. Notifications produce no response.
    pub fn handle_value(&self, handler: &mut dyn CourseToolHandler, value: Value) -> Outcome {
        let incoming = match wire::classify(value) {
            Ok(incoming) => incoming,
            Err(error) => {
                return Outcome::respond(wire::error_response(Value::Null, &error));
            }
        };
        match incoming {
            Incoming::Notification { .. } => Outcome::ignore(),
            Incoming::Request { id, method, params } => self.dispatch(handler, id, method, params),
        }
    }

    /// Handle one raw stdio line. Invalid JSON is a parse-error response;
    /// the server keeps serving either way.
    pub fn handle_line(&self, handler: &mut dyn CourseToolHandler, line: &str) -> Outcome {
        if line.trim().is_empty() {
            return Outcome::ignore();
        }
        let value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(error) => {
                let wire_error = WireError::Parse(error.to_string());
                return Outcome::respond(wire::error_response(Value::Null, &wire_error));
            }
        };
        self.handle_value(handler, value)
    }

    fn dispatch(
        &self,
        handler: &mut dyn CourseToolHandler,
        id: Value,
        method: String,
        params: Value,
    ) -> Outcome {
        match method.as_str() {
            "initialize" => Outcome::respond(wire::success_response(id, self.initialize_result())),
            "ping" => Outcome::respond(wire::success_response(id, json!({}))),
            "tools/list" => {
                Outcome::respond(wire::success_response(id, json!({ "tools": self.tools })))
            }
            "tools/call" => self.tools_call(handler, id, params),
            "shutdown" => Outcome::stop(wire::success_response(id, json!({}))),
            _ => Outcome::respond(wire::error_response(
                id,
                &WireError::MethodNotFound { method },
            )),
        }
    }

    fn initialize_result(&self) -> Value {
        json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {
                "tools": { "listChanged": false }
            },
            "serverInfo": server_info(),
        })
    }

    fn tools_call(&self, handler: &mut dyn CourseToolHandler, id: Value, params: Value) -> Outcome {
        // Protocol-level failures (unknown tool, unparseable arguments) are
        // JSON-RPC error responses; handler failures are in-band `isError`
        // tool results.
        match self.call_tool(handler, params) {
            Ok(result) => Outcome::respond(wire::success_response(id, result)),
            Err(error) => Outcome::respond(wire::error_response(id, &error)),
        }
    }

    /// Route one `tools/call` and render the MCP tool result.
    fn call_tool(
        &self,
        handler: &mut dyn CourseToolHandler,
        params: Value,
    ) -> Result<Value, WireError> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| WireError::InvalidParams {
                target: "tools/call".into(),
                message: "missing tool name".into(),
            })?
            .to_string();
        let arguments = match params.get("arguments") {
            None | Some(Value::Null) => json!({}),
            Some(value @ Value::Object(_)) => value.clone(),
            Some(_) => {
                return Err(WireError::InvalidParams {
                    target: name.clone(),
                    message: "arguments must be an object".into(),
                })
            }
        };
        let handler_outcome = match name.as_str() {
            "course_create" => {
                let parsed: CourseCreateParams = parse_arguments(&name, arguments)?;
                handler
                    .course_create(parsed.stage)
                    .map(|outcome| serde_json::to_value(outcome).unwrap_or_default())
            }
            "course_get" => {
                let parsed: CourseGetParams = parse_arguments(&name, arguments)?;
                let request = parsed.into_request()?;
                handler
                    .course_get(request)
                    .map(|result| serde_json::to_value(&result).unwrap_or_default())
            }
            "course_apply" => {
                let parsed: CourseApplyParams = parse_arguments(&name, arguments)?;
                handler
                    .course_apply(parsed.operations)
                    .map(|outcome| serde_json::to_value(outcome).unwrap_or_default())
            }
            "course_validate" => handler
                .course_validate()
                .map(|result| serde_json::to_value(&result).unwrap_or_default()),
            _ => {
                return Err(WireError::InvalidParams {
                    target: name.clone(),
                    message: format!("unknown tool {name:?}"),
                })
            }
        };
        Ok(match handler_outcome {
            Ok(content) => json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string(&content).unwrap_or_default(),
                }],
                "structuredContent": content,
            }),
            Err(failure) => json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string(&failure.to_json()).unwrap_or_default(),
                }],
                "structuredContent": failure.to_json(),
                "isError": true,
            }),
        })
    }
}

/// Deserialize tool arguments, mapping serde failures to a wire error.
fn parse_arguments<T: serde::de::DeserializeOwned>(
    tool: &str,
    arguments: Value,
) -> Result<T, WireError> {
    serde_json::from_value(arguments).map_err(|error| WireError::InvalidParams {
        target: tool.to_string(),
        message: error.to_string(),
    })
}

#[cfg(test)]
mod mcp_wire_server_tests;
