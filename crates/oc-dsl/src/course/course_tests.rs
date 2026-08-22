//! Unit tests for the course aggregate.

use super::*;
use serde_json::json;

fn stage() -> Stage {
    serde_json::from_value(json!({
        "id": "stage-1",
        "name": "Test Course",
        "createdAt": 1,
        "updatedAt": 1
    }))
    .unwrap()
}

fn scene(id: &str, order: i64) -> Scene {
    serde_json::from_value(json!({
        "id": id,
        "stageId": "stage-1",
        "title": format!("Scene {id}"),
        "order": order,
        "type": "quiz",
        "content": {
            "type": "quiz",
            "questions": [
                { "id": "q1", "type": "single", "question": "Ready?" }
            ]
        }
    }))
    .unwrap()
}

#[test]
fn ordered_scenes_sort_by_order_stably() {
    let course = Course::new(
        stage(),
        vec![scene("b", 2), scene("a", 1), scene("d", 2), scene("c", 1)],
    );
    let ordered: Vec<&str> = course
        .ordered_scenes()
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    // Equal orders keep stored (archive) order.
    assert_eq!(ordered, ["a", "c", "b", "d"]);
}

#[test]
fn scene_lookup_by_id() {
    let course = Course::new(stage(), vec![scene("a", 1), scene("b", 2)]);
    assert_eq!(course.scene("b").unwrap().title, "Scene b");
    assert!(course.scene("missing").is_none());
}

#[test]
fn validate_delegates_to_stage_and_scene_rules() {
    // Valid stage + scenes -> valid course.
    let ok = Course::new(stage(), vec![scene("a", 1)]);
    assert!(ok.validate().valid);

    // A scene that fails its own structural rules breaks the course.
    let mut empty_quiz = scene("empty", 2);
    if let crate::stage::SceneContent::Quiz(quiz) = &mut empty_quiz.content {
        quiz.questions.clear();
    }
    let broken = Course::new(stage(), vec![scene("a", 1), empty_quiz]);
    let result = broken.validate();
    assert!(!result.valid);
    assert!(result
        .issues
        .iter()
        .any(|i| i.code == "scene.quiz.empty_questions"));
}
