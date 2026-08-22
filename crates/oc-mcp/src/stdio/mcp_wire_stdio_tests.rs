//! Stdio loop tests: full lifecycle over in-memory streams, stdout purity,
//! and EOF/shutdown termination.

use std::io::Cursor;

use serde_json::{json, Value};

use super::*;
use crate::server::{CourseToolHandler, McpServer};
use crate::{INVALID_PARAMS, METHOD_NOT_FOUND, PARSE_ERROR, PROTOCOL_VERSION};

#[derive(Default)]
struct CountingHandler {
    calls: usize,
}

impl CourseToolHandler for CountingHandler {
    fn course_create(
        &mut self,
        _stage: crate::Stage,
    ) -> Result<crate::CourseCreateOutcome, crate::ToolCallFailure> {
        self.calls += 1;
        Ok(crate::CourseCreateOutcome { revision: 1 })
    }

    fn course_get(
        &mut self,
        _request: crate::CourseGetRequest,
    ) -> Result<crate::CourseGetResult, crate::ToolCallFailure> {
        self.calls += 1;
        Ok(crate::CourseGetResult::Outline {
            title: "T".into(),
            revision: 1,
            scenes: vec![],
        })
    }

    fn course_apply(
        &mut self,
        _operations: Vec<crate::CourseOperation>,
    ) -> Result<crate::CourseApplyOutcome, crate::ToolCallFailure> {
        self.calls += 1;
        Ok(crate::CourseApplyOutcome {
            revision: 2,
            affected_scene_ids: vec![],
        })
    }

    fn course_validate(&mut self) -> Result<crate::CourseValidation, crate::ToolCallFailure> {
        self.calls += 1;
        Ok(crate::CourseValidation {
            valid: true,
            issues: vec![],
        })
    }
}

/// Run a script of input lines through the serve loop.
fn run_script(lines: &[&str]) -> (String, usize) {
    let server = McpServer::new();
    let mut handler = CountingHandler::default();
    let input: String = lines
        .iter()
        .map(|line| format!("{line}\n"))
        .collect::<Vec<_>>()
        .concat();
    let mut output = Vec::new();
    serve(&server, &mut handler, Cursor::new(input), &mut output).unwrap();
    (String::from_utf8(output).unwrap(), handler.calls)
}

fn parse_lines(output: &str) -> Vec<Value> {
    output
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| serde_json::from_str(line).expect("stdout carries one JSON frame per line"))
        .collect()
}

#[test]
fn full_lifecycle_initialize_list_call_shutdown() {
    let stage = include_str!("../../../oc-dsl/tests/fixtures/dsl/stage.json");
    let (output, calls) = run_script(&[
        &serde_json::to_string(&json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": PROTOCOL_VERSION, "capabilities": {} }
        }))
        .unwrap(),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        &serde_json::to_string(&json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": { "name": "course_create", "arguments": { "stage": serde_json::from_str::<Value>(stage).unwrap() } }
        }))
        .unwrap(),
        r#"{"jsonrpc":"2.0","id":4,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"shutdown"}"#,
    ]);

    let frames = parse_lines(&output);
    assert_eq!(
        frames.len(),
        5,
        "one response per request, none per notification"
    );
    assert_eq!(frames[0]["id"], 1);
    assert_eq!(frames[0]["result"]["serverInfo"]["name"], "opencourse");
    assert_eq!(frames[1]["result"]["tools"].as_array().unwrap().len(), 4);
    assert_eq!(frames[2]["result"]["structuredContent"]["revision"], 1);
    assert_eq!(frames[3]["result"], json!({}));
    assert_eq!(frames[4]["result"], json!({}));
    assert_eq!(calls, 1);

    // Stdout purity: nothing but protocol frames ever hits the stream.
    for line in output.lines() {
        let value: Value = serde_json::from_str(line).expect("every stdout line is one JSON frame");
        assert!(value.is_object());
    }
}

#[test]
fn eof_ends_the_loop_cleanly_without_shutdown() {
    let (output, calls) = run_script(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
    ]);
    assert_eq!(parse_lines(&output).len(), 2);
    assert_eq!(calls, 0);
}

#[test]
fn bad_lines_produce_error_frames_and_do_not_stop_the_server() {
    let (output, _) = run_script(&[
        "not json at all",
        r#"{"jsonrpc":"2.0","id":"s","method":"bogus/method"}"#,
        r#"{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"nope"}}"#,
        "",
        r#"{"jsonrpc":"2.0","id":10,"method":"ping"}"#,
    ]);
    let frames = parse_lines(&output);
    assert_eq!(frames.len(), 4);
    assert_eq!(frames[0]["id"], Value::Null);
    assert_eq!(frames[0]["error"]["code"], PARSE_ERROR);
    assert_eq!(frames[1]["error"]["code"], METHOD_NOT_FOUND);
    assert_eq!(frames[1]["id"], "s");
    assert_eq!(frames[2]["error"]["code"], INVALID_PARAMS);
    assert_eq!(frames[3]["result"], json!({}), "server still serving");
}

#[test]
fn shutdown_stops_before_later_input_is_processed() {
    let (output, calls) = run_script(&[
        r#"{"jsonrpc":"2.0","id":1,"method":"shutdown"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#,
    ]);
    let frames = parse_lines(&output);
    assert_eq!(frames.len(), 1, "no response after shutdown");
    assert_eq!(calls, 0);
}
