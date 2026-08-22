use std::io::{BufRead, BufReader, Read, Write};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{json, Value};

static NEXT: AtomicUsize = AtomicUsize::new(0);

const STAGE_FIXTURE: &str = include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json");
const SLIDE_FIXTURE: &str = include_str!("../../oc-dsl/tests/fixtures/dsl/scene-slide.json");
const QUIZ_FIXTURE: &str = include_str!("../../oc-dsl/tests/fixtures/dsl/scene-quiz.json");

#[test]
fn mcp_agent_creates_edits_validates_and_rolls_back_over_stdio() {
    let dir = test_dir();
    let course_path = dir.join("agent-course.cr");
    let mut child = Command::new(env!("CARGO_BIN_EXE_opencourse"))
        .args(["mcp", &course_path.display().to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start opencourse MCP server");
    let mut input = child.stdin.take().expect("child stdin");
    let mut output = BufReader::new(child.stdout.take().expect("child stdout"));

    let initialize = call(&mut input, &mut output, 1, "initialize", json!({}));
    assert_eq!(initialize["result"]["protocolVersion"], "2025-06-18");

    let list = call(&mut input, &mut output, 2, "tools/list", json!({}));
    let names: Vec<&str> = list["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .map(|tool| tool["name"].as_str().expect("tool name"))
        .collect();
    assert_eq!(
        names,
        [
            "course_create",
            "course_get",
            "course_apply",
            "course_validate"
        ]
    );

    let stage: Value = serde_json::from_str(STAGE_FIXTURE).expect("stage fixture");
    let created = call(
        &mut input,
        &mut output,
        3,
        "tools/call",
        json!({ "name": "course_create", "arguments": { "stage": stage } }),
    );
    assert_eq!(created["result"]["structuredContent"]["revision"], 1);

    let fetched = call(
        &mut input,
        &mut output,
        4,
        "tools/call",
        json!({ "name": "course_get", "arguments": { "selector": "stage" } }),
    );
    let stage_id = fetched["result"]["structuredContent"]["stage"]["id"]
        .as_str()
        .expect("returned Stage id")
        .to_owned();

    let mut slide: Value = serde_json::from_str(SLIDE_FIXTURE).expect("slide fixture");
    let mut quiz: Value = serde_json::from_str(QUIZ_FIXTURE).expect("quiz fixture");
    slide["stageId"] = stage_id.clone().into();
    quiz["stageId"] = stage_id.clone().into();
    let applied = call(
        &mut input,
        &mut output,
        5,
        "tools/call",
        json!({
            "name": "course_apply",
            "arguments": {
                "operations": [
                    { "op": "add_scene", "scene": slide },
                    { "op": "add_scene", "scene": quiz }
                ]
            }
        }),
    );
    assert_eq!(applied["result"]["structuredContent"]["revision"], 2);

    let valid = call(
        &mut input,
        &mut output,
        6,
        "tools/call",
        json!({ "name": "course_validate", "arguments": {} }),
    );
    assert_eq!(valid["result"]["structuredContent"]["valid"], true);

    let mut first: Value = serde_json::from_str(SLIDE_FIXTURE).expect("slide fixture");
    first["id"] = "scene-slide-2".into();
    first["title"] = "A change that must roll back".into();
    first["order"] = 3.into();
    first["stageId"] = stage_id.clone().into();
    let mut second: Value = serde_json::from_str(QUIZ_FIXTURE).expect("quiz fixture");
    second["id"] = "scene-quiz-2".into();
    second["order"] = 4.into();
    second["stageId"] = "wrong-stage".into();
    let rejected = call(
        &mut input,
        &mut output,
        7,
        "tools/call",
        json!({
            "name": "course_apply",
            "arguments": {
                "operations": [
                    { "op": "add_scene", "scene": first },
                    { "op": "add_scene", "scene": second }
                ]
            }
        }),
    );
    assert_eq!(rejected["result"]["isError"], true);
    assert_eq!(
        rejected["result"]["structuredContent"]["code"],
        "invalid_operations"
    );

    let outline = call(
        &mut input,
        &mut output,
        8,
        "tools/call",
        json!({ "name": "course_get", "arguments": { "selector": "outline" } }),
    );
    assert_eq!(
        outline["result"]["structuredContent"]["scenes"]
            .as_array()
            .expect("outline scenes")
            .len(),
        2
    );

    let shutdown = call(&mut input, &mut output, 9, "shutdown", json!({}));
    assert_eq!(shutdown["result"], json!({}));
    drop(input);
    drop(output);
    let status = child.wait().expect("wait for MCP server");
    assert!(status.success());
    let mut stderr = String::new();
    child
        .stderr
        .take()
        .expect("child stderr")
        .read_to_string(&mut stderr)
        .expect("read stderr");
    assert!(
        stderr.is_empty(),
        "successful MCP session wrote stderr: {stderr}"
    );
    assert!(course_path.exists());
    assert!(std::fs::metadata(&course_path).unwrap().len() > 0);
    std::fs::remove_dir_all(dir).unwrap();
}

fn call(
    input: &mut ChildStdin,
    output: &mut BufReader<ChildStdout>,
    id: i64,
    method: &str,
    params: Value,
) -> Value {
    writeln!(
        input,
        "{}",
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        })
    )
    .expect("write request");
    input.flush().expect("flush request");
    let mut line = String::new();
    output.read_line(&mut line).expect("read response");
    assert!(!line.is_empty(), "MCP server ended before response");
    serde_json::from_str(&line).expect("stdout contains only JSON-RPC frames")
}

fn test_dir() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "opencourse-mcp-agent-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&path).unwrap();
    path
}
