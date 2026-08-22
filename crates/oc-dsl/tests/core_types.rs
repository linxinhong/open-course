//! M0-02 integration tests for the DSL core types.
//!
//! Coverage (per the task card's acceptance criteria):
//! - fixture deserialization for Stage, slide Scene, quiz Scene, and the full
//!   MVP Action set;
//! - round-trip serialization preserving the wire JSON value;
//! - field naming / enum tags matching the `@openmaic/dsl` wire format;
//! - `contentRev` wire name, numeric type, and default behaviour pinned;
//! - invalid enum tags / missing required fields produce errors, never panics.

use oc_dsl::{
    Action, Scene, SceneContent, SceneType, Slide, SlideContent, SlideTheme, Stage,
    WbDrawLineAction, WbEditOperation, WbShapeKind,
};
use serde_json::Value;

fn parse<T: serde::de::DeserializeOwned>(json: &str) -> T {
    serde_json::from_str(json).unwrap_or_else(|e| panic!("failed to deserialize fixture: {e}"))
}

/// Recursively normalise every JSON number to `f64` so round-trip comparison is
/// number-representation agnostic (the DSL models geometry as `f64`, so an
/// integer `80` in source JSON is serialised back as `80.0` — the same JSON
/// number, but a different `serde_json::Number` representation). Structure,
/// field names, and enum tags are still compared exactly.
fn canonicalize(value: &Value) -> Value {
    match value {
        Value::Number(n) => {
            Value::Number(serde_json::Number::from_f64(n.as_f64().expect("number")).unwrap())
        }
        Value::Array(items) => Value::Array(items.iter().map(canonicalize).collect()),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(k, v)| (k.clone(), canonicalize(v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// Deserialize to the typed value, serialize it back, and assert the JSON value
/// is unchanged up to number representation.
fn assert_round_trip<T>(json: &str)
where
    T: serde::de::DeserializeOwned + serde::Serialize,
{
    let original: Value = serde_json::from_str(json).expect("fixture is valid JSON");
    let typed: T = serde_json::from_str(json).expect("typed deserialization");
    let reparsed: Value = serde_json::to_value(&typed).expect("serialization");
    assert_eq!(
        canonicalize(&original),
        canonicalize(&reparsed),
        "round-trip must preserve the JSON value"
    );
}

fn minimal_slide() -> Slide {
    Slide {
        id: "s1".to_string(),
        viewport_size: 1280.0,
        viewport_ratio: 1.6,
        theme: SlideTheme {
            background_color: "#ffffff".to_string(),
            theme_colors: vec!["#5b9bd5".to_string()],
            font_color: "#333333".to_string(),
            font_name: "Microsoft YaHei".to_string(),
            outline: None,
            shadow: None,
        },
        elements: vec![],
        background: None,
        animations: None,
        turning_mode: None,
        section_tag: None,
        r#type: None,
        script: None,
    }
}

fn minimal_slide_scene(id: &str) -> Scene {
    Scene {
        id: id.to_string(),
        stage_id: "st1".to_string(),
        title: "t".to_string(),
        order: 1,
        content_rev: None,
        scene_type: SceneType::Slide,
        content: SceneContent::Slide(SlideContent {
            schema_version: None,
            canvas: Box::new(minimal_slide()),
        }),
        actions: None,
        whiteboards: None,
        multi_agent: None,
        created_at: None,
        updated_at: None,
    }
}

// ---------------------------------------------------------------------------
// Fixture deserialization
// ---------------------------------------------------------------------------

#[test]
fn stage_fixture_deserializes() {
    let stage: Stage = parse(include_str!("fixtures/dsl/stage.json"));
    assert_eq!(stage.id, "stage-1");
    assert_eq!(stage.name, "Quantum Basics");
    assert_eq!(stage.created_at, 1_750_000_000_000);
    assert_eq!(stage.language_directive.as_deref(), Some("zh-CN"));
    assert_eq!(
        stage.agent_ids.as_deref(),
        Some(&["agent-a".to_string()][..])
    );
    let configs = stage
        .generated_agent_configs
        .as_ref()
        .expect("configs present");
    assert_eq!(configs.len(), 1);
    assert_eq!(configs[0].priority, 1);
    assert_eq!(
        configs[0].voice_design.as_ref().unwrap().identity,
        "female adult"
    );
    let manifest = stage.video_manifest.as_ref().expect("manifest present");
    assert_eq!(manifest.len(), 1);
    assert_eq!(manifest["media-ref-1"].prompt, "Render an atom");
    assert_eq!(stage.interactive_mode, Some(false));
}

#[test]
fn slide_scene_fixture_deserializes() {
    let scene: Scene = parse(include_str!("fixtures/dsl/scene-slide.json"));
    assert_eq!(scene.scene_type, SceneType::Slide);
    assert_eq!(scene.content_rev, Some(2));
    assert_eq!(scene.actions.as_ref().map(Vec::len), Some(2));
    let content = match &scene.content {
        SceneContent::Slide(c) => c,
        _ => panic!("expected slide content"),
    };
    assert_eq!(content.schema_version, Some(1));
    assert_eq!(content.canvas.elements.len(), 2);
    assert_eq!(content.canvas.theme.font_name, "Microsoft YaHei");
}

#[test]
fn quiz_scene_fixture_deserializes() {
    let scene: Scene = parse(include_str!("fixtures/dsl/scene-quiz.json"));
    assert_eq!(scene.scene_type, SceneType::Quiz);
    let content = match &scene.content {
        SceneContent::Quiz(c) => c,
        _ => panic!("expected quiz content"),
    };
    assert_eq!(content.questions.len(), 3);
    assert_eq!(
        content.questions[0].answer.as_deref(),
        Some(&["A".to_string()][..])
    );
    assert_eq!(content.questions[0].points, Some(1));
    assert_eq!(
        content.questions[1].answer.as_deref(),
        Some(&["A".to_string(), "C".to_string()][..])
    );
    assert_eq!(content.questions[2].has_answer, Some(false));
}

#[test]
fn action_fixture_covers_all_contract_actions() {
    let scene: Scene = parse(include_str!("fixtures/dsl/scene-actions.json"));
    let actions = scene.actions.as_ref().expect("actions present");
    assert_eq!(actions.len(), 21, "all 21 contract action types");
    for action in actions {
        // Every action must serialize back to a JSON object carrying the
        // canonical `type` tag (checked inside round-trip below).
        let value = serde_json::to_value(action).expect("action serializes");
        assert!(value.as_object().unwrap().contains_key("type"));
    }
}

// ---------------------------------------------------------------------------
// Round-trip wire fidelity
// ---------------------------------------------------------------------------

#[test]
fn fixtures_round_trip_to_identical_json_value() {
    assert_round_trip::<Stage>(include_str!("fixtures/dsl/stage.json"));
    assert_round_trip::<Scene>(include_str!("fixtures/dsl/scene-slide.json"));
    assert_round_trip::<Scene>(include_str!("fixtures/dsl/scene-quiz.json"));
    assert_round_trip::<Scene>(include_str!("fixtures/dsl/scene-actions.json"));
}

#[test]
fn wire_names_follow_openmaic_camel_case() {
    let scene = minimal_slide_scene("sc1");
    let value = serde_json::to_value(&scene).expect("serialize");
    let obj = value.as_object().expect("object");
    assert_eq!(obj["id"], "sc1");
    assert_eq!(obj["stageId"], "st1");
    assert_eq!(obj["type"], "slide");
    assert_eq!(obj["order"], 1);
    assert!(
        !obj.contains_key("contentRev"),
        "absent contentRev is omitted"
    );

    let action = Action::WbDrawLine(WbDrawLineAction {
        id: "a".to_string(),
        title: None,
        description: None,
        element_id: None,
        start_x: 0.0,
        start_y: 0.0,
        end_x: 100.0,
        end_y: 100.0,
        color: None,
        width: None,
        style: None,
        points: None,
    });
    let value = serde_json::to_value(&action).expect("serialize");
    let obj = value.as_object().expect("object");
    assert_eq!(obj["type"], "wb_draw_line");
    assert_eq!(obj["startX"], 0.0);
    assert_eq!(obj["endY"], 100.0);
}

// ---------------------------------------------------------------------------
// contentRev pinning
// ---------------------------------------------------------------------------

#[test]
fn content_rev_wire_name_presence_and_type() {
    // Present in the slide fixture.
    let slide: Scene = parse(include_str!("fixtures/dsl/scene-slide.json"));
    assert_eq!(slide.content_rev, Some(2));
    let value = serde_json::to_value(&slide).expect("serialize");
    assert_eq!(value["contentRev"], 2);

    // Absent → None and omitted from output.
    let mut no_rev = slide.clone();
    no_rev.content_rev = None;
    let value = serde_json::to_value(&no_rev).expect("serialize");
    assert!(!value.as_object().unwrap().contains_key("contentRev"));

    // Non-integer contentRev is a type error, not a panic.
    let bad: Result<Scene, _> = serde_json::from_str(
        r##"{
          "id": "s", "stageId": "st", "title": "t", "order": 1,
          "contentRev": "two", "type": "slide",
          "content": { "type": "slide", "canvas": { "id": "c", "viewportSize": 1280,
            "viewportRatio": 1.6, "theme": { "backgroundColor": "#fff", "themeColors": [],
            "fontColor": "#333", "fontName": "f" }, "elements": [] } }
        }"##,
    );
    assert!(
        bad.is_err(),
        "non-integer contentRev must fail deserialization"
    );
}

// ---------------------------------------------------------------------------
// Required fields / invalid tags error out (never panic)
// ---------------------------------------------------------------------------

#[test]
fn missing_required_fields_error_without_panicking() {
    let cases: &[&str] = &[
        r#"{"id":"a","type":"spotlight"}"#, // missing elementId
        r#"{"id":"a","type":"laser"}"#,     // missing elementId
        r#"{"id":"a","type":"speech"}"#,    // missing text
        r#"{"id":"a","type":"wb_draw_shape","shape":"circle","x":0,"y":0,"width":10}"#, // missing height
        r#"{"id":"a","type":"wb_draw_chart","chartType":"bar"}"#, // missing data/x/y/width/height
        r#"{"id":"a","type":"wb_draw_table"}"#,                   // missing x/y/width/height/data
        r#"{"id":"a","type":"wb_draw_code","language":"py"}"#,    // missing code/x/y
        r#"{"id":"a","type":"wb_edit_code","elementId":"e"}"#,    // missing operation
        r#"{"id":"a","type":"wb_draw_line","startX":0,"startY":0,"endX":1}"#, // missing endY
        r#"{"id":"a","type":"discussion"}"#,                      // missing topic
        r#"{"id":"a","type":"widget_setState"}"#,                 // missing state
        r#"{"id":"a","type":"widget_highlight"}"#,                // missing target
    ];
    for case in cases {
        let result: Result<Action, _> = serde_json::from_str(case);
        assert!(result.is_err(), "expected an error for {case}");
    }
}

#[test]
fn invalid_enum_tags_error_without_panicking() {
    let bad_action: Result<Action, _> = serde_json::from_str(r#"{"id":"a","type":"teleport"}"#);
    assert!(bad_action.is_err());

    let bad_scene: Result<Scene, _> = serde_json::from_str(
        r#"{"id":"s","stageId":"st","title":"t","order":1,"type":"pbl",
           "content":{"type":"pbl","problem":"x"}}"#,
    );
    assert!(
        bad_scene.is_err(),
        "PBL content is out of MVP scope and must fail typed deserialization"
    );

    let bad_operation: Result<Action, _> = serde_json::from_str(
        r#"{"id":"a","type":"wb_edit_code","elementId":"e","operation":"undo"}"#,
    );
    assert!(bad_operation.is_err());
}

#[test]
fn shape_kind_and_edit_operation_round_trip() {
    assert_eq!(
        serde_json::from_str::<WbShapeKind>("\"rectangle\"").expect("shape"),
        WbShapeKind::Rectangle
    );
    assert_eq!(
        serde_json::to_string(&WbEditOperation::ReplaceLines).expect("op"),
        "\"replace_lines\""
    );
}
