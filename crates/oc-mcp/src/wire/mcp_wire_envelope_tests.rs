//! Envelope tests: JSON-RPC 2.0 classification and response rendering.

use serde_json::{json, Value};

use super::*;

#[test]
fn valid_request_is_classified() {
    let incoming = classify(json!({
        "jsonrpc": "2.0",
        "id": 7,
        "method": "tools/list",
        "params": { "cursor": null }
    }))
    .unwrap();
    assert_eq!(
        incoming,
        Incoming::Request {
            id: json!(7),
            method: "tools/list".into(),
            params: json!({ "cursor": null }),
        }
    );
}

#[test]
fn missing_params_defaults_to_empty_object() {
    let incoming = classify(json!({
        "jsonrpc": "2.0",
        "id": "a",
        "method": "ping"
    }))
    .unwrap();
    assert_eq!(
        incoming,
        Incoming::Request {
            id: json!("a"),
            method: "ping".into(),
            params: json!({}),
        }
    );
}

#[test]
fn absent_or_null_id_means_notification() {
    let a = classify(json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    }))
    .unwrap();
    assert_eq!(
        a,
        Incoming::Notification {
            method: "notifications/initialized".into()
        }
    );
    let b = classify(json!({ "jsonrpc": "2.0", "id": null, "method": "canceled" })).unwrap();
    assert_eq!(
        b,
        Incoming::Notification {
            method: "canceled".into()
        }
    );
}

#[test]
fn malformed_messages_are_invalid_request() {
    for value in [
        json!("not an object"),
        json!([1, 2]),
        json!({ "jsonrpc": "1.0", "id": 1, "method": "ping" }),
        json!({ "id": 1, "method": "ping" }),
        json!({ "jsonrpc": "2.0", "id": 1 }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "" }),
        json!({ "jsonrpc": "2.0", "id": 1, "method": "ping", "params": [1, 2] }),
        json!({ "jsonrpc": "2.0", "id": true, "method": "ping" }),
    ] {
        let rendered = value.to_string();
        assert!(
            matches!(classify(value), Err(WireError::InvalidRequest(_))),
            "expected InvalidRequest for {rendered}"
        );
    }
}

#[test]
fn error_codes_are_standard_jsonrpc() {
    assert_eq!(WireError::Parse("x".into()).code(), PARSE_ERROR);
    assert_eq!(
        WireError::InvalidRequest("x".into()).code(),
        INVALID_REQUEST
    );
    assert_eq!(
        WireError::MethodNotFound { method: "x".into() }.code(),
        METHOD_NOT_FOUND
    );
    assert_eq!(
        WireError::InvalidParams {
            target: "t".into(),
            message: "m".into()
        }
        .code(),
        INVALID_PARAMS
    );
    assert_eq!(WireError::Internal("x".into()).code(), INTERNAL_ERROR);
}

#[test]
fn error_response_carries_code_message_and_data() {
    let error = WireError::MethodNotFound {
        method: "bogus".into(),
    };
    let response = error_response(json!(3), &error);
    assert_eq!(response["jsonrpc"], "2.0");
    assert_eq!(response["id"], 3);
    assert_eq!(response["error"]["code"], METHOD_NOT_FOUND);
    assert!(response["error"]["message"]
        .as_str()
        .unwrap()
        .contains("bogus"));
    assert_eq!(response["error"]["data"]["method"], "bogus");

    // Failures without structured data omit the field entirely.
    let parse = WireError::Parse("trailing".into());
    let response = error_response(Value::Null, &parse);
    assert_eq!(response["id"], Value::Null);
    assert!(response["error"].get("data").is_none());
}

#[test]
fn success_response_envelope() {
    let response = success_response(json!("id-1"), json!({ "ok": true }));
    assert_eq!(response["jsonrpc"], "2.0");
    assert_eq!(response["id"], "id-1");
    assert_eq!(response["result"]["ok"], true);
}
