//! File-host bridge tests: MCP dispatch against a real `.cr` on disk.

use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{json, Value};

use super::*;
use crate::server::McpServer;

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn test_dir() -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "opencourse-mcp-course-tool-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&path).unwrap();
    path
}

const STAGE_FIXTURE: &str = include_str!("../../../oc-dsl/tests/fixtures/dsl/stage.json");
const SLIDE_FIXTURE: &str = include_str!("../../../oc-dsl/tests/fixtures/dsl/scene-slide.json");
const QUIZ_FIXTURE: &str = include_str!("../../../oc-dsl/tests/fixtures/dsl/scene-quiz.json");

fn stage_value() -> Value {
    serde_json::from_str(STAGE_FIXTURE).unwrap()
}

fn slide_value() -> Value {
    serde_json::from_str(SLIDE_FIXTURE).unwrap()
}

fn quiz_value() -> Value {
    serde_json::from_str(QUIZ_FIXTURE).unwrap()
}

/// One `tools/call` through the real server dispatch.
fn call(server: &McpServer, host: &mut FileHost, id: i64, name: &str, arguments: Value) -> Value {
    server
        .handle_value(
            host,
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "method": "tools/call",
                "params": { "name": name, "arguments": arguments }
            }),
        )
        .response
        .unwrap()
}

/// Hand-build a `.cr` with arbitrary entries (unknown fields, raw bytes).
fn build_cr(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let manifest = json!({
        "formatVersion": "0.1.0",
        "dslVersion": "0.1.0",
        "title": "Hand Built",
        "revision": 1
    });
    let stage = json!({
        "id": "stage-1",
        "name": "Hand Built",
        "createdAt": 1,
        "updatedAt": 1
    });
    let mut cursor = std::io::Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut write_json = |name: &str, value: &Value| {
        writer.start_file(name, options).unwrap();
        writer
            .write_all(&serde_json::to_vec(value).unwrap())
            .unwrap();
    };
    write_json("manifest.json", &manifest);
    write_json("stage.json", &stage);
    for (name, bytes) in entries {
        writer.start_file(*name, options).unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap();
    cursor.into_inner()
}

fn manifest_with_version(version: &str) -> Value {
    json!({
        "formatVersion": version,
        "dslVersion": "0.1.0",
        "title": "T",
        "revision": 1
    })
}

fn minimal_stage() -> Value {
    json!({ "id": "stage-1", "name": "T", "createdAt": 1, "updatedAt": 1 })
}

#[test]
fn create_get_apply_validate_round_trip_through_real_dispatch() {
    let dir = test_dir();
    let target = dir.join("course.cr");
    let server = McpServer::new();
    let mut host = FileHost::new(&target);

    // create: file did not exist, now it does at revision 1.
    let response = call(
        &server,
        &mut host,
        1,
        "course_create",
        json!({ "stage": stage_value() }),
    );
    assert_eq!(response["result"]["structuredContent"]["revision"], 1);
    assert!(target.exists());

    // get outline: fresh course has no scenes yet.
    let response = call(
        &server,
        &mut host,
        2,
        "course_get",
        json!({ "selector": "outline" }),
    );
    let outline = &response["result"]["structuredContent"];
    assert_eq!(outline["kind"], "outline");
    assert_eq!(outline["revision"], 1);
    assert_eq!(outline["scenes"].as_array().unwrap().len(), 0);

    // apply: add the slide (with actions) and the quiz in one batch.
    let response = call(
        &server,
        &mut host,
        3,
        "course_apply",
        json!({
            "operations": [
                { "op": "add_scene", "scene": slide_value() },
                { "op": "add_scene", "scene": quiz_value() },
            ]
        }),
    );
    let content = &response["result"]["structuredContent"];
    assert_eq!(content["revision"], 2);
    assert_eq!(
        content["affectedSceneIds"],
        json!(["scene-slide-1", "scene-quiz-1"])
    );

    // get scenes: full documents with actions, in requested order.
    let response = call(
        &server,
        &mut host,
        4,
        "course_get",
        json!({ "selector": "scenes", "sceneIds": ["scene-slide-1", "scene-quiz-1"] }),
    );
    let scenes = &response["result"]["structuredContent"]["scenes"];
    assert_eq!(scenes.as_array().unwrap().len(), 2);
    assert_eq!(scenes[0]["id"], "scene-slide-1");
    assert_eq!(scenes[0]["actions"].as_array().unwrap().len(), 2);
    assert_eq!(scenes[1]["id"], "scene-quiz-1");

    // validate: the reloaded course is structurally valid.
    let response = call(&server, &mut host, 5, "course_validate", json!({}));
    assert_eq!(response["result"]["structuredContent"]["valid"], true);

    let container = Container::load(&std::fs::read(&target).unwrap()).unwrap();
    let course = container.course().unwrap();
    assert!(course.validate().valid);
    assert_eq!(course.scenes.len(), 2);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn failing_batch_lands_nothing_and_keeps_bytes() {
    let dir = test_dir();
    let target = dir.join("course.cr");
    let server = McpServer::new();
    let mut host = FileHost::new(&target);

    call(
        &server,
        &mut host,
        1,
        "course_create",
        json!({ "stage": stage_value() }),
    );
    let before = std::fs::read(&target).unwrap();

    // First operation would succeed alone; the second is invalid.
    let mut bad_slide = slide_value();
    bad_slide["stageId"] = json!("wrong-stage");
    let response = call(
        &server,
        &mut host,
        2,
        "course_apply",
        json!({
            "operations": [
                { "op": "add_scene", "scene": quiz_value() },
                { "op": "add_scene", "scene": bad_slide },
            ]
        }),
    );
    let result = &response["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["code"], "invalid_operations");
    let issues = result["structuredContent"]["details"].as_array().unwrap();
    assert!(issues
        .iter()
        .any(|issue| issue["operationIndex"] == 1 && issue["code"] == "scene.stage_id_mismatch"));

    // Nothing landed: the target bytes are identical.
    assert_eq!(std::fs::read(&target).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replace_preserves_runtime_unknown_fields_scenes_and_entries() {
    let dir = test_dir();
    let target = dir.join("course.cr");

    // Hand-built course: slide scene with an unknown field, quiz scene, a
    // runtime stream, an asset, and an unknown top-level entry.
    let mut slide = slide_value();
    slide["futureSceneField"] = json!({ "keep": [1, 2, 3] });
    let runtime_line = b"{\"id\":\"v1\",\"type\":\"scene_visit\",\"time\":1,\"sceneId\":\"scene-slide-1\",\"contentRev\":2,\"transition\":\"enter\"}\n";
    let bytes = build_cr(&[
        (
            "scenes/scene-slide-1.json",
            &serde_json::to_vec(&slide).unwrap(),
        ),
        (
            "scenes/scene-quiz-1.json",
            &serde_json::to_vec(&quiz_value()).unwrap(),
        ),
        ("runtime/visit.jsonl", runtime_line),
        ("assets/logo.png", b"\x89PNG fake-bytes"),
        ("unknown-entry.txt", b"unknown-content"),
    ]);
    std::fs::write(&target, bytes).unwrap();
    let before_runtime = runtime_line.to_vec();

    let server = McpServer::new();
    let mut host = FileHost::new(&target);

    // Replace the quiz scene with a modified title.
    let mut replaced_quiz = quiz_value();
    replaced_quiz["title"] = json!("Quiz: replaced");
    let response = call(
        &server,
        &mut host,
        1,
        "course_apply",
        json!({
            "operations": [
                { "op": "replace_scene", "sceneId": "scene-quiz-1", "scene": replaced_quiz }
            ]
        }),
    );
    assert_eq!(response["result"]["structuredContent"]["revision"], 2);

    let reloaded = Container::load(&std::fs::read(&target).unwrap()).unwrap();
    // Quiz replaced: new title, bumped contentRev.
    let quiz = reloaded.scene_raw("scene-quiz-1").unwrap();
    assert_eq!(quiz["title"], "Quiz: replaced");
    assert_eq!(quiz["contentRev"], 2);
    // Slide untouched, including its unknown field.
    let slide_raw = reloaded.scene_raw("scene-slide-1").unwrap();
    assert_eq!(slide_raw["futureSceneField"]["keep"], json!([1, 2, 3]));
    assert_eq!(slide_raw["contentRev"], 2);
    // Runtime stream byte-identical, asset and unknown entry preserved.
    assert_eq!(
        reloaded.entry_bytes("runtime/visit.jsonl"),
        Some(before_runtime.as_slice())
    );
    assert_eq!(
        reloaded.entry_bytes("assets/logo.png"),
        Some(b"\x89PNG fake-bytes".as_slice())
    );
    assert_eq!(
        reloaded.entry_bytes("unknown-entry.txt"),
        Some(b"unknown-content".as_slice())
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn future_format_refuses_apply_and_keeps_bytes() {
    let dir = test_dir();
    let target = dir.join("course.cr");

    let mut cursor = std::io::Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file("manifest.json", options).unwrap();
    writer
        .write_all(&serde_json::to_vec(&manifest_with_version("9.9.9")).unwrap())
        .unwrap();
    writer.start_file("stage.json", options).unwrap();
    writer
        .write_all(&serde_json::to_vec(&minimal_stage()).unwrap())
        .unwrap();
    writer.finish().unwrap();
    std::fs::write(&target, cursor.into_inner()).unwrap();
    let before = std::fs::read(&target).unwrap();

    let server = McpServer::new();
    let mut host = FileHost::new(&target);

    // apply is refused as an in-band structured error.
    let response = call(
        &server,
        &mut host,
        1,
        "course_apply",
        json!({
            "operations": [
                { "op": "add_scene", "scene": quiz_value() }
            ]
        }),
    );
    let result = &response["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["code"], "not_writable");
    assert_eq!(std::fs::read(&target).unwrap(), before);

    // Read-only diagnosis still works on a future-stamped course.
    let response = call(&server, &mut host, 2, "course_validate", json!({}));
    assert_eq!(response["result"]["structuredContent"]["valid"], true);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn create_refuses_existing_target() {
    let dir = test_dir();
    let target = dir.join("course.cr");
    let server = McpServer::new();
    let mut host = FileHost::new(&target);

    call(
        &server,
        &mut host,
        1,
        "course_create",
        json!({ "stage": stage_value() }),
    );
    let before = std::fs::read(&target).unwrap();

    let response = call(
        &server,
        &mut host,
        2,
        "course_create",
        json!({ "stage": stage_value() }),
    );
    let result = &response["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["code"], "target_exists");
    assert_eq!(std::fs::read(&target).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn read_tools_on_missing_target_report_structured_load_failure() {
    let dir = test_dir();
    let target = dir.join("missing.cr");
    let server = McpServer::new();
    let mut host = FileHost::new(&target);

    for (id, name, arguments) in [
        (1, "course_get", json!({ "selector": "outline" })),
        (
            2,
            "course_apply",
            json!({
                "operations": [ { "op": "add_scene", "scene": quiz_value() } ]
            }),
        ),
        (3, "course_validate", json!({})),
    ] {
        let response = call(&server, &mut host, id, name, arguments);
        let result = &response["result"];
        assert_eq!(result["isError"], true, "{name} must fail in-band");
        assert_eq!(
            result["structuredContent"]["code"], "course_load_failed",
            "{name} load failure"
        );
    }
    assert!(!target.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn empty_batch_is_a_structured_rejection() {
    let dir = test_dir();
    let target = dir.join("course.cr");
    let server = McpServer::new();
    let mut host = FileHost::new(&target);
    call(
        &server,
        &mut host,
        1,
        "course_create",
        json!({ "stage": stage_value() }),
    );
    let before = std::fs::read(&target).unwrap();

    let response = call(
        &server,
        &mut host,
        2,
        "course_apply",
        json!({ "operations": [] }),
    );
    let result = &response["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["code"], "invalid_operations");
    assert_eq!(std::fs::read(&target).unwrap(), before);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn stdio_end_to_end_against_a_real_file() {
    use std::io::Cursor;

    let dir = test_dir();
    let target = dir.join("course.cr");
    let server = McpServer::new();
    let mut host = FileHost::new(&target);

    let script = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#.to_string(),
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_string(),
        serde_json::to_string(&json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "course_create", "arguments": { "stage": stage_value() } }
        }))
        .unwrap(),
        serde_json::to_string(&json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": {
                "name": "course_apply",
                "arguments": {
                    "operations": [
                        { "op": "add_scene", "scene": slide_value() },
                        { "op": "add_scene", "scene": quiz_value() },
                    ]
                }
            }
        }))
        .unwrap(),
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"course_validate"}}"#
            .to_string(),
        r#"{"jsonrpc":"2.0","id":5,"method":"shutdown"}"#.to_string(),
    ];
    let input = script
        .iter()
        .map(|line| format!("{line}\n"))
        .collect::<String>();
    let mut output = Vec::new();
    crate::stdio::serve(&server, &mut host, Cursor::new(input), &mut output).unwrap();
    let output = String::from_utf8(output).unwrap();
    let frames: Vec<Value> = output
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(frames.len(), 5);
    assert_eq!(frames[0]["result"]["serverInfo"]["name"], "opencourse");
    assert_eq!(frames[1]["result"]["structuredContent"]["revision"], 1);
    assert_eq!(frames[2]["result"]["structuredContent"]["revision"], 2);
    assert_eq!(frames[3]["result"]["structuredContent"]["valid"], true);
    assert_eq!(frames[4]["result"], json!({}));

    let container = Container::load(&std::fs::read(&target).unwrap()).unwrap();
    assert!(container.course().unwrap().validate().valid);
    std::fs::remove_dir_all(dir).unwrap();
}
