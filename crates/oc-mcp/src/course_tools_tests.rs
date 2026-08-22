use crate::course_tools::{
    CourseGetRequest, CourseGetResult, CourseOperation, CourseToolError, CourseTools, M1_TOOL_NAMES,
};
use oc_dsl::{Scene, Stage};
use oc_format::Container;
use oc_format::{RuntimeRecord, SessionPhase};

fn stage() -> Stage {
    serde_json::from_str(include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json")).unwrap()
}

fn slide() -> Scene {
    serde_json::from_str(include_str!(
        "../../oc-dsl/tests/fixtures/dsl/scene-slide.json"
    ))
    .unwrap()
}

fn quiz() -> Scene {
    serde_json::from_str(include_str!(
        "../../oc-dsl/tests/fixtures/dsl/scene-quiz.json"
    ))
    .unwrap()
}

fn populated() -> Container {
    let tools = CourseTools::new();
    let empty = tools.course_create(stage()).unwrap().apply().unwrap();
    tools
        .course_apply(
            &empty,
            vec![
                CourseOperation::AddScene { scene: slide() },
                CourseOperation::AddScene { scene: quiz() },
            ],
        )
        .unwrap()
        .apply()
        .unwrap()
}

#[test]
fn agent_authoring_registry_contains_exactly_four_tools() {
    assert_eq!(
        M1_TOOL_NAMES,
        [
            "course_create",
            "course_get",
            "course_apply",
            "course_validate"
        ]
    );
}

#[test]
fn agent_authoring_create_and_batch_apply_reload_valid_course() {
    let container = populated();
    let reloaded = Container::load(&container.save().unwrap()).unwrap();
    let course = reloaded.course().unwrap();
    assert!(course.validate().valid);
    assert_eq!(course.scenes.len(), 2);
    assert!(course.scenes.iter().any(|scene| scene.actions.is_some()));
    assert_eq!(reloaded.manifest().revision, 2);
}

#[test]
fn agent_authoring_get_is_targeted_ordered_and_read_only() {
    let tools = CourseTools::new();
    let container = populated();
    let before = container.save().unwrap();
    let result = tools
        .course_get(&container, CourseGetRequest::Outline)
        .unwrap();
    let CourseGetResult::Outline { scenes, .. } = result else {
        panic!("expected outline")
    };
    assert_eq!(
        scenes.iter().map(|scene| scene.order).collect::<Vec<_>>(),
        [1, 2]
    );
    let result = tools
        .course_get(
            &container,
            CourseGetRequest::Scenes(vec!["scene-quiz-1".into()]),
        )
        .unwrap();
    let CourseGetResult::Scenes { scenes } = result else {
        panic!("expected scenes")
    };
    assert_eq!(scenes[0].id, "scene-quiz-1");
    assert_eq!(container.save().unwrap(), before);
}

#[test]
fn agent_authoring_bad_second_operation_rolls_back_first() {
    let tools = CourseTools::new();
    let empty = tools.course_create(stage()).unwrap().apply().unwrap();
    let before = empty.save().unwrap();
    let mut bad_quiz = quiz();
    bad_quiz.stage_id = "wrong-stage".into();
    let error = tools
        .course_apply(
            &empty,
            vec![
                CourseOperation::AddScene { scene: slide() },
                CourseOperation::AddScene { scene: bad_quiz },
            ],
        )
        .unwrap_err();
    let CourseToolError::InvalidOperations { issues } = error else {
        panic!("expected operation issues")
    };
    assert!(issues.iter().any(|issue| issue.operation_index == Some(1)));
    assert_eq!(empty.save().unwrap(), before);
    assert!(empty.course().unwrap().scenes.is_empty());
}

#[test]
fn agent_authoring_replace_bumps_revision_and_content_revision() {
    let tools = CourseTools::new();
    let container = populated();
    let old_revision = container.manifest().revision;
    let old_content_revision = container
        .course()
        .unwrap()
        .scene("scene-slide-1")
        .unwrap()
        .content_rev
        .unwrap();
    let mut replacement = slide();
    replacement.title = "Replacement".into();
    replacement.content_rev = Some(999);
    let updated = tools
        .course_apply(
            &container,
            vec![CourseOperation::ReplaceScene {
                scene_id: "scene-slide-1".into(),
                scene: replacement,
            }],
        )
        .unwrap()
        .apply()
        .unwrap();
    let scene = updated
        .course()
        .unwrap()
        .scene("scene-slide-1")
        .unwrap()
        .clone();
    assert_eq!(scene.title, "Replacement");
    assert_eq!(scene.content_rev, Some(old_content_revision + 1));
    assert_eq!(updated.manifest().revision, old_revision + 1);
    assert_eq!(container.manifest().revision, old_revision);
}

#[test]
fn agent_authoring_replace_preserves_runtime_unknown_stage_and_other_entries() {
    let tools = CourseTools::new();
    let mut container = populated();
    let mut raw_stage = container.stage_raw().clone();
    raw_stage["futureStageField"] = serde_json::json!({ "keep": true });
    container.set_stage_json(&raw_stage).unwrap();
    container
        .set_entry_bytes("assets/keep.bin", vec![1, 2, 3, 4])
        .unwrap();
    container
        .append_runtime_record(
            "session",
            &RuntimeRecord::Session {
                runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
                id: "session-1".into(),
                time: 1,
                phase: SessionPhase::Start,
            },
        )
        .unwrap();
    let runtime_before = container
        .entry_bytes("runtime/session.jsonl")
        .unwrap()
        .to_vec();
    let asset_before = container.entry_bytes("assets/keep.bin").unwrap().to_vec();
    let quiz_before = container.scene_raw("scene-quiz-1").unwrap().clone();

    let mut replacement = slide();
    replacement.title = "Changed".into();
    let updated = tools
        .course_apply(
            &container,
            vec![CourseOperation::ReplaceScene {
                scene_id: "scene-slide-1".into(),
                scene: replacement,
            }],
        )
        .unwrap()
        .apply()
        .unwrap();

    assert_eq!(updated.stage_raw()["futureStageField"]["keep"], true);
    assert_eq!(
        updated.entry_bytes("runtime/session.jsonl"),
        Some(runtime_before.as_slice())
    );
    assert_eq!(
        updated.entry_bytes("assets/keep.bin"),
        Some(asset_before.as_slice())
    );
    assert_eq!(updated.scene_raw("scene-quiz-1"), Some(&quiz_before));
}

#[test]
fn agent_authoring_empty_batch_is_rejected_without_revision_change() {
    let tools = CourseTools::new();
    let container = populated();
    let revision = container.manifest().revision;
    assert!(matches!(
        tools.course_apply(&container, vec![]),
        Err(CourseToolError::InvalidOperations { .. })
    ));
    assert_eq!(container.manifest().revision, revision);
}

#[test]
fn agent_authoring_validate_returns_structured_issues() {
    let tools = CourseTools::new();
    let container = populated();
    let report = tools.course_validate(&container).unwrap();
    assert!(report.valid);
    assert!(report.issues.is_empty());
}
