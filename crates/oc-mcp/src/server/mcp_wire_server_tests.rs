//! Server tests: lifecycle dispatch, exact tool contract, and injectable
//! handler routing.

use serde_json::{json, Value};

use super::*;
use crate::wire::WireError;
use crate::{INVALID_PARAMS, INVALID_REQUEST, M1_TOOL_NAMES, METHOD_NOT_FOUND, PARSE_ERROR};

/// Records every call and answers with canned results (or a failure).
#[derive(Default)]
struct FakeHandler {
    create_stage: Option<Stage>,
    get_request: Option<CourseGetRequest>,
    applied_operations: Option<Vec<CourseOperation>>,
    validate_calls: usize,
    fail_create: bool,
}

impl CourseToolHandler for FakeHandler {
    fn course_create(&mut self, stage: Stage) -> Result<CourseCreateOutcome, ToolCallFailure> {
        if self.fail_create {
            return Err(ToolCallFailure {
                code: "invalid_stage".into(),
                message: "stage failed validation".into(),
                details: Some(json!([{ "code": "stage.missing_name", "path": "/name" }])),
            });
        }
        self.create_stage = Some(stage);
        Ok(CourseCreateOutcome { revision: 1 })
    }

    fn course_get(
        &mut self,
        request: CourseGetRequest,
    ) -> Result<CourseGetResult, ToolCallFailure> {
        self.get_request = Some(request);
        Ok(CourseGetResult::Outline {
            title: "T".into(),
            revision: 3,
            scenes: vec![],
        })
    }

    fn course_apply(
        &mut self,
        operations: Vec<CourseOperation>,
    ) -> Result<CourseApplyOutcome, ToolCallFailure> {
        self.applied_operations = Some(operations);
        Ok(CourseApplyOutcome {
            revision: 4,
            affected_scene_ids: vec!["scene-1".into()],
        })
    }

    fn course_validate(&mut self) -> Result<CourseValidation, ToolCallFailure> {
        self.validate_calls += 1;
        Ok(CourseValidation {
            valid: true,
            issues: vec![],
        })
    }
}

fn server() -> McpServer {
    McpServer::new()
}

fn request(id: Value, method: &str, params: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })
}

#[test]
fn initialize_reports_protocol_capabilities_and_identity() {
    let mut handler = FakeHandler::default();
    let outcome = server().handle_value(
        &mut handler,
        request(
            json!(1),
            "initialize",
            json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": { "name": "test", "version": "0" }
            }),
        ),
    );
    let response = outcome.response.unwrap();
    assert!(!outcome.stop);
    assert_eq!(response["id"], 1);
    assert_eq!(response["result"]["protocolVersion"], PROTOCOL_VERSION);
    assert_eq!(
        response["result"]["capabilities"]["tools"]["listChanged"],
        false
    );
    assert_eq!(response["result"]["serverInfo"]["name"], "opencourse");
    assert_eq!(
        response["result"]["serverInfo"]["version"],
        env!("CARGO_PKG_VERSION")
    );
}

#[test]
fn initialized_notification_and_ping() {
    let mut handler = FakeHandler::default();
    // Notifications never produce a response.
    let outcome = server().handle_value(
        &mut handler,
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    );
    assert_eq!(outcome.response, None);

    let outcome = server().handle_value(&mut handler, request(json!(2), "ping", json!({})));
    assert_eq!(outcome.response.unwrap()["result"], json!({}));
}

#[test]
fn tools_list_exposes_exactly_the_four_course_tools() {
    let mut handler = FakeHandler::default();
    let outcome = server().handle_value(&mut handler, request(json!(1), "tools/list", json!({})));
    let tools = outcome.response.unwrap()["result"]["tools"].clone();
    let names: Vec<&str> = tools
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    assert_eq!(names.len(), 4, "exactly four tools, no more, no fewer");
    assert_eq!(
        names,
        [
            "course_create",
            "course_get",
            "course_apply",
            "course_validate"
        ]
    );
    for tool in tools.as_array().unwrap() {
        assert!(tool["description"].as_str().unwrap().len() > 10);
        assert_eq!(tool["inputSchema"]["type"], "object");
    }
    // The wire contract is locked to the M1 tool names.
    assert_eq!(server().tool_names(), M1_TOOL_NAMES.to_vec());
}

#[test]
fn tool_schemas_snapshot_the_nested_contracts() {
    let mut handler = FakeHandler::default();
    let outcome = server().handle_value(&mut handler, request(json!(1), "tools/list", json!({})));
    let tools = outcome.response.unwrap()["result"]["tools"].clone();
    let by_name = |name: &str| -> Value {
        tools
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == name)
            .unwrap()["inputSchema"]
            .clone()
    };

    // course_create: {stage} required, Stage schema embedded verbatim from
    // the upstream contract (same source as our serde types).
    let create = by_name("course_create");
    assert_eq!(create["required"], json!(["stage"]));
    assert_eq!(create["additionalProperties"], false);
    assert_eq!(create["properties"]["stage"]["$ref"], "#/definitions/Stage");
    assert!(create["definitions"]["Stage"].is_object());

    // course_get: selector enum, sceneIds only meaningful with scenes.
    let get = by_name("course_get");
    assert_eq!(get["required"], json!(["selector"]));
    assert_eq!(
        get["properties"]["selector"]["enum"],
        json!(["outline", "stage", "scenes"])
    );
    assert_eq!(get["properties"]["sceneIds"]["minItems"], 1);

    // course_apply: non-empty operations, tagged variants with the nested
    // Scene contract referenced once from the root definitions.
    let apply = by_name("course_apply");
    assert_eq!(apply["required"], json!(["operations"]));
    assert_eq!(apply["properties"]["operations"]["minItems"], 1);
    let items = apply["properties"]["operations"]["items"]["anyOf"].clone();
    assert_eq!(items[0]["properties"]["op"]["const"], "add_scene");
    assert_eq!(items[0]["required"], json!(["op", "scene"]));
    assert_eq!(items[1]["properties"]["op"]["const"], "replace_scene");
    assert_eq!(items[1]["required"], json!(["op", "sceneId", "scene"]));
    assert_eq!(
        items[0]["properties"]["scene"]["$ref"],
        "#/definitions/SerializedScene"
    );
    assert!(apply["definitions"]["SerializedScene"].is_object());
    assert_eq!(apply["additionalProperties"], false);

    // course_validate: no arguments.
    let validate = by_name("course_validate");
    assert_eq!(validate["properties"], json!({}));
    assert_eq!(validate["additionalProperties"], false);

    // Same-source lock: the embedded definitions are byte-identical to the
    // upstream fixtures our DSL compatibility tests pin.
    let (stage_source, scene_source) = crate::schemas::bundled_schema_sources();
    let stage_fixture: Value = serde_json::from_str(include_str!(
        "../../../oc-dsl/tests/fixtures/openmaic/stage.schema.json"
    ))
    .unwrap();
    let scene_fixture: Value = serde_json::from_str(include_str!(
        "../../../oc-dsl/tests/fixtures/openmaic/scene.schema.json"
    ))
    .unwrap();
    let bundled_stage: Value = serde_json::from_str(stage_source).unwrap();
    let bundled_scene: Value = serde_json::from_str(scene_source).unwrap();
    assert_eq!(create["definitions"], stage_fixture["definitions"]);
    assert_eq!(apply["definitions"], scene_fixture["definitions"]);
    assert_eq!(bundled_stage, stage_fixture);
    assert_eq!(bundled_scene, scene_fixture);
}

const SLIDE_FIXTURE: &str = include_str!("../../../oc-dsl/tests/fixtures/dsl/scene-slide.json");

#[test]
fn tools_call_routes_nested_json_arguments_to_the_handler() {
    let mut handler = FakeHandler::default();
    let stage: Value = serde_json::from_str(include_str!(
        "../../../oc-dsl/tests/fixtures/dsl/stage.json"
    ))
    .unwrap();
    let scene: Value = serde_json::from_str(SLIDE_FIXTURE).unwrap();

    // course_create with a nested Stage document.
    let outcome = server().handle_value(
        &mut handler,
        request(
            json!(1),
            "tools/call",
            json!({ "name": "course_create", "arguments": { "stage": stage } }),
        ),
    );
    let result = outcome.response.unwrap()["result"].clone();
    assert_eq!(result["structuredContent"]["revision"], 1);
    assert_eq!(
        result["content"][0]["text"],
        serde_json::to_string(&json!({ "revision": 1 })).unwrap()
    );
    assert!(result.get("isError").is_none());
    assert_eq!(handler.create_stage.as_ref().unwrap().id, "stage-1");

    // course_get with the scenes selector.
    let outcome = server().handle_value(
        &mut handler,
        request(
            json!(2),
            "tools/call",
            json!({
                "name": "course_get",
                "arguments": { "selector": "scenes", "sceneIds": ["scene-slide-1"] }
            }),
        ),
    );
    assert_eq!(
        outcome.response.unwrap()["result"]["structuredContent"]["kind"],
        "outline"
    );
    assert!(matches!(
        handler.get_request,
        Some(CourseGetRequest::Scenes(ref ids)) if ids == &["scene-slide-1".to_string()]
    ));

    // course_apply with a nested Scene inside an operations batch.
    let outcome = server().handle_value(
        &mut handler,
        request(
            json!(3),
            "tools/call",
            json!({
                "name": "course_apply",
                "arguments": {
                    "operations": [
                        { "op": "add_scene", "scene": scene }
                    ]
                }
            }),
        ),
    );
    assert_eq!(
        outcome.response.unwrap()["result"]["structuredContent"]["revision"],
        4
    );
    let applied = handler.applied_operations.clone().unwrap();
    assert_eq!(applied.len(), 1);
    assert!(
        matches!(&applied[0], CourseOperation::AddScene { scene } if scene.id == "scene-slide-1")
    );

    // course_validate without arguments.
    let outcome = server().handle_value(
        &mut handler,
        request(json!(4), "tools/call", json!({ "name": "course_validate" })),
    );
    assert_eq!(
        outcome.response.unwrap()["result"]["structuredContent"]["valid"],
        true
    );
    assert_eq!(handler.validate_calls, 1);
}

#[test]
fn handler_failures_are_in_band_is_error_results() {
    let mut handler = FakeHandler {
        fail_create: true,
        ..FakeHandler::default()
    };
    let outcome = server().handle_value(
        &mut handler,
        request(
            json!(1),
            "tools/call",
            json!({
                "name": "course_create",
                "arguments": { "stage": { "id": "s", "name": "n", "createdAt": 1, "updatedAt": 1 } }
            }),
        ),
    );
    let response = outcome.response.unwrap();
    let result = &response["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["code"], "invalid_stage");
    assert_eq!(result["structuredContent"]["details"][0]["path"], "/name");
    // Still a JSON-RPC success envelope (id echoed, no error object).
    assert_eq!(response["id"], 1);
    assert!(response.get("error").is_none());
}

#[test]
fn unknown_tool_and_bad_arguments_are_protocol_errors() {
    let mut handler = FakeHandler::default();
    let outcome = server().handle_value(
        &mut handler,
        request(json!(1), "tools/call", json!({ "name": "course_bogus" })),
    );
    let response = outcome.response.unwrap();
    assert_eq!(response["error"]["code"], INVALID_PARAMS);
    assert_eq!(response["error"]["data"]["target"], "course_bogus");

    // Nested argument that does not match the Stage shape.
    let outcome = server().handle_value(
        &mut handler,
        request(
            json!(2),
            "tools/call",
            json!({ "name": "course_create", "arguments": { "stage": { "id": 42 } } }),
        ),
    );
    let response = outcome.response.unwrap();
    assert_eq!(response["error"]["code"], INVALID_PARAMS);
    assert_eq!(response["error"]["data"]["target"], "course_create");
    assert!(!response["error"]["message"].as_str().unwrap().is_empty());

    // Empty sceneIds selector.
    let outcome = server().handle_value(
        &mut handler,
        request(
            json!(3),
            "tools/call",
            json!({ "name": "course_get", "arguments": { "selector": "scenes", "sceneIds": [] } }),
        ),
    );
    assert_eq!(outcome.response.unwrap()["error"]["code"], INVALID_PARAMS);
}

#[test]
fn unknown_method_is_method_not_found_and_server_continues() {
    let mut handler = FakeHandler::default();
    let outcome =
        server().handle_value(&mut handler, request(json!(9), "resources/list", json!({})));
    let response = outcome.response.unwrap();
    assert_eq!(response["error"]["code"], METHOD_NOT_FOUND);
    assert_eq!(response["error"]["data"]["method"], "resources/list");

    // The server keeps serving after the failure.
    let outcome = server().handle_value(&mut handler, request(json!(10), "ping", json!({})));
    assert_eq!(outcome.response.unwrap()["result"], json!({}));
}

#[test]
fn bad_json_and_invalid_envelopes_keep_the_server_alive() {
    let mut handler = FakeHandler::default();
    let outcome = server().handle_line(&mut handler, "{not json");
    let response = outcome.response.unwrap();
    assert_eq!(response["id"], Value::Null);
    assert_eq!(response["error"]["code"], PARSE_ERROR);

    let outcome = server().handle_value(&mut handler, json!({ "id": 1, "method": "ping" }));
    assert_eq!(outcome.response.unwrap()["error"]["code"], INVALID_REQUEST);

    // Blank lines are ignored silently.
    assert_eq!(server().handle_line(&mut handler, "   ").response, None);

    // Still healthy afterwards.
    let outcome = server().handle_value(&mut handler, request(json!(1), "ping", json!({})));
    assert_eq!(outcome.response.unwrap()["result"], json!({}));
}

#[test]
fn shutdown_responds_and_stops() {
    let mut handler = FakeHandler::default();
    let outcome = server().handle_value(&mut handler, request(json!(1), "shutdown", json!({})));
    let response = outcome.response.unwrap();
    assert_eq!(response["result"], json!({}));
    assert!(outcome.stop, "shutdown must stop the stdio loop");
}

#[test]
fn wire_error_data_never_leaks_argument_content() {
    let error = WireError::InvalidParams {
        target: "course_apply".into(),
        message: "arguments must be an object".into(),
    };
    assert_eq!(error.data(), json!({ "target": "course_apply" }));
}
