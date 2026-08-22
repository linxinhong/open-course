//! JSON-RPC 2.0 envelope for the MCP stdio transport.
//!
//! Messages are single-line JSON objects (`jsonrpc: "2.0"`), one per line.
//! Requests carry a string-or-number `id` and always get exactly one
//! response; notifications carry no usable `id` and never get one. Every
//! protocol-level failure maps to a typed [`WireError`] with its standard
//! JSON-RPC error code - the server keeps serving after any of them.

use serde_json::{json, Value};
use thiserror::Error;

/// Standard JSON-RPC error code: invalid JSON.
pub const PARSE_ERROR: i64 = -32700;
/// Standard JSON-RPC error code: not a valid request object.
pub const INVALID_REQUEST: i64 = -32600;
/// Standard JSON-RPC error code: method does not exist.
pub const METHOD_NOT_FOUND: i64 = -32601;
/// Standard JSON-RPC error code: invalid method parameters.
pub const INVALID_PARAMS: i64 = -32602;
/// Standard JSON-RPC error code: internal error.
pub const INTERNAL_ERROR: i64 = -32603;

/// Protocol-level failures. Mapped 1:1 onto JSON-RPC error codes; each
/// variant also contributes structured `data` to the error object.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WireError {
    /// The line is not valid JSON (`-32700`).
    #[error("oc-mcp wire: parse error: {0}")]
    Parse(String),

    /// The message is not a valid JSON-RPC 2.0 request (`-32600`).
    #[error("oc-mcp wire: invalid request: {0}")]
    InvalidRequest(String),

    /// The method does not exist (`-32601`).
    #[error("oc-mcp wire: unknown method {method:?}")]
    MethodNotFound {
        /// The unknown method name.
        method: String,
    },

    /// The parameters are invalid for the method or tool (`-32602`).
    #[error("oc-mcp wire: invalid params: {message}")]
    InvalidParams {
        /// What the params were invalid for (method or tool name).
        target: String,
        /// Human-readable reason.
        message: String,
    },

    /// An unexpected internal failure (`-32603`).
    #[error("oc-mcp wire: internal error: {0}")]
    Internal(String),
}

impl WireError {
    /// The standard JSON-RPC error code for this failure.
    pub fn code(&self) -> i64 {
        match self {
            Self::Parse(_) => PARSE_ERROR,
            Self::InvalidRequest(_) => INVALID_REQUEST,
            Self::MethodNotFound { .. } => METHOD_NOT_FOUND,
            Self::InvalidParams { .. } => INVALID_PARAMS,
            Self::Internal(_) => INTERNAL_ERROR,
        }
    }

    /// Structured `data` for the error object (never contains caller
    /// content beyond names).
    pub fn data(&self) -> Value {
        match self {
            Self::Parse(_) | Self::InvalidRequest(_) | Self::Internal(_) => Value::Null,
            Self::MethodNotFound { method } => json!({ "method": method }),
            Self::InvalidParams { target, .. } => json!({ "target": target }),
        }
    }
}

/// A parsed incoming message.
#[derive(Debug, Clone, PartialEq)]
pub enum Incoming {
    /// A request expecting exactly one response.
    Request {
        /// Caller-supplied correlation id (string or number).
        id: Value,
        /// Method name.
        method: String,
        /// Params object (empty object when absent).
        params: Value,
    },
    /// A notification expecting no response.
    Notification {
        /// Method name.
        method: String,
    },
}

/// Classify a decoded message value.
///
/// Notifications (no `id`, or JSON `null` id) never produce a response,
/// including unknown notification methods - replying to a notification
/// would corrupt clients that match responses by id.
pub fn classify(value: Value) -> Result<Incoming, WireError> {
    let Some(object) = value.as_object() else {
        return Err(WireError::InvalidRequest(
            "message must be an object".into(),
        ));
    };
    if object.get("jsonrpc") != Some(&Value::String("2.0".into())) {
        return Err(WireError::InvalidRequest(
            "jsonrpc must be the string \"2.0\"".into(),
        ));
    }
    let Some(Value::String(method)) = object.get("method") else {
        return Err(WireError::InvalidRequest("method must be a string".into()));
    };
    if method.is_empty() {
        return Err(WireError::InvalidRequest("method must not be empty".into()));
    }
    let params = match object.get("params") {
        None | Some(Value::Null) => json!({}),
        Some(value @ Value::Object(_)) => value.clone(),
        Some(_) => return Err(WireError::InvalidRequest("params must be an object".into())),
    };
    let is_notification = match object.get("id") {
        None | Some(Value::Null) => true,
        Some(Value::String(_)) | Some(Value::Number(_)) => false,
        Some(_) => {
            return Err(WireError::InvalidRequest(
                "id must be a string or a number".into(),
            ))
        }
    };
    if is_notification {
        return Ok(Incoming::Notification {
            method: method.clone(),
        });
    }
    Ok(Incoming::Request {
        id: object.get("id").expect("checked id above").clone(),
        method: method.clone(),
        params,
    })
}

/// Build a success response envelope.
pub fn success_response(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// Build an error response envelope.
pub fn error_response(id: Value, error: &WireError) -> Value {
    let mut payload = json!({
        "code": error.code(),
        "message": error.to_string(),
    });
    let data = error.data();
    if !data.is_null() {
        payload["data"] = data;
    }
    json!({ "jsonrpc": "2.0", "id": id, "error": payload })
}

#[cfg(test)]
mod mcp_wire_envelope_tests;
