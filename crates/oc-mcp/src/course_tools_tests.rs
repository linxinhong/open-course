use crate::course_tools::{CourseTools, M1_TOOL_NAMES};
use oc_format::Container;
use oc_generate::provider::FakeProvider;

#[test]
fn course_tool_registry_contains_exactly_the_m1_tools() {
    assert_eq!(
        M1_TOOL_NAMES,
        ["course_create", "course_outline", "course_scene_regenerate"]
    );
}

fn generated_responses() -> Vec<Result<String, oc_generate::provider::ProviderError>> {
    let stage = include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json");
    let outline = format!(
        r#"{{"stage":{stage},"scenes":[{{"id":"scene-slide-1","title":"What is an atom?","type":"slide"}},{{"id":"scene-quiz-1","title":"Atom check","type":"quiz"}}]}}"#
    );
    vec![
        Ok(outline),
        Ok(include_str!("../../oc-dsl/tests/fixtures/dsl/scene-slide.json").into()),
        Ok(include_str!("../../oc-dsl/tests/fixtures/dsl/scene-quiz.json").into()),
    ]
}

#[test]
fn course_create_is_side_effect_free_until_apply_then_reloads() {
    let tools = CourseTools::new(FakeProvider::from_responses(generated_responses()));
    let command = tools.course_create("atoms").unwrap();
    let container = command.apply().unwrap();
    let bytes = container.save().unwrap();
    let reloaded = Container::load(&bytes).unwrap();
    assert!(reloaded.course().unwrap().validate().valid);
    assert!(reloaded
        .entry_names()
        .any(|name| name.starts_with("prompts/")));
}

#[test]
fn outline_is_read_only_and_ordered() {
    let tools = CourseTools::new(FakeProvider::default());
    let created = CourseTools::new(FakeProvider::from_responses(generated_responses()))
        .course_create("atoms")
        .unwrap()
        .apply()
        .unwrap();
    let before = created.save().unwrap();
    let outline = tools.course_outline(&created).unwrap();
    assert_eq!(
        outline.scenes.iter().map(|s| s.order).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(before, created.save().unwrap());
}

#[test]
fn regeneration_updates_only_target_scene_and_manifest_history() {
    let original = CourseTools::new(FakeProvider::from_responses(generated_responses()))
        .course_create("atoms")
        .unwrap()
        .apply()
        .unwrap();
    let before = original.save().unwrap();
    let target = original
        .course()
        .unwrap()
        .scene("scene-slide-1")
        .unwrap()
        .clone();
    let tools = CourseTools::new(FakeProvider::from_responses([Ok(include_str!(
        "../../oc-dsl/tests/fixtures/dsl/scene-slide.json"
    )
    .into())]));
    let updated = tools
        .course_scene_regenerate(&original, "scene-slide-1", 1)
        .unwrap()
        .apply()
        .unwrap();
    assert_eq!(original.save().unwrap(), before);
    let updated_course = updated.course().unwrap();
    let scene = updated_course.scene("scene-slide-1").unwrap();
    assert_eq!(scene.content_rev, Some(target.content_rev.unwrap() + 1));
    assert_eq!(
        updated.manifest().revision,
        original.manifest().revision + 1
    );
    assert_eq!(
        updated
            .manifest()
            .changes
            .last()
            .unwrap()
            .scene_id
            .as_deref(),
        Some("scene-slide-1")
    );
}
