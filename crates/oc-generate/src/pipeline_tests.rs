use crate::pipeline::{CourseGenerationRequest, CourseGenerator, GenerationPhase, PipelineError};
use crate::provider::FakeProvider;

#[test]
fn pipeline_rejects_an_empty_topic_before_calling_a_provider() {
    assert!(matches!(
        CourseGenerationRequest::new("  "),
        Err(PipelineError::EmptyTopic)
    ));
}

#[test]
fn invalid_scene_json_is_repaired_in_its_own_bounded_phase() {
    let stage = include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json");
    let outline = format!(
        r#"{{"stage":{stage},"scenes":[{{"id":"scene-slide-1","title":"What is an atom?","type":"slide"}},{{"id":"scene-quiz-1","title":"Atom check","type":"quiz"}}]}}"#
    );
    let provider = FakeProvider::from_responses([
        Ok(outline),
        Ok("not json".into()),
        Ok(include_str!("../../oc-dsl/tests/fixtures/dsl/scene-slide.json").into()),
        Ok(include_str!("../../oc-dsl/tests/fixtures/dsl/scene-quiz.json").into()),
    ]);
    let output = CourseGenerator::new(provider)
        .generate(&CourseGenerationRequest::new("atoms").unwrap())
        .unwrap();
    assert!(output.course.validate().valid);
    assert_eq!(
        output
            .prompts
            .iter()
            .filter(|p| p.phase == GenerationPhase::Repair)
            .count(),
        1
    );
}

#[test]
fn regeneration_preserves_identity_and_does_not_mutate_source() {
    let source: oc_dsl::Scene = serde_json::from_str(include_str!(
        "../../oc-dsl/tests/fixtures/dsl/scene-slide.json"
    ))
    .unwrap();
    let provider = FakeProvider::from_responses([Ok(include_str!(
        "../../oc-dsl/tests/fixtures/dsl/scene-slide.json"
    )
    .into())]);
    let output = CourseGenerator::new(provider)
        .regenerate_scene(&source, 1)
        .unwrap();
    assert_eq!(output.scene.id, source.id);
    assert_eq!(output.scene.stage_id, source.stage_id);
    assert_eq!(output.scene.order, source.order);
    assert_eq!(
        output.scene.content_rev,
        Some(source.content_rev.unwrap() + 1)
    );
    assert_eq!(source.content_rev, Some(2));
}

#[test]
fn pipeline_generates_a_valid_slide_and_quiz_course_with_prompt_evidence() {
    let stage = include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json");
    let outline = format!(
        r#"{{"stage":{stage},"scenes":[{{"id":"scene-slide-1","title":"What is an atom?","type":"slide"}},{{"id":"scene-quiz-1","title":"Atom check","type":"quiz"}}]}}"#
    );
    let provider = FakeProvider::from_responses([
        Ok(outline),
        Ok(include_str!("../../oc-dsl/tests/fixtures/dsl/scene-slide.json").to_string()),
        Ok(include_str!("../../oc-dsl/tests/fixtures/dsl/scene-quiz.json").to_string()),
    ]);
    let output = CourseGenerator::new(provider)
        .generate(&CourseGenerationRequest::new("atoms").unwrap())
        .unwrap();
    assert!(output.course.validate().valid);
    assert_eq!(output.course.scenes.len(), 2);
    assert_eq!(output.prompts.len(), 3);
    assert_eq!(output.events.len(), 3);
}
