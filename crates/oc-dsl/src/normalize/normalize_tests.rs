//! Unit tests for the normalization module.

use super::*;
use crate::slides::{Slide, SlideTheme};
use crate::stage::{Scene, SceneContent, SceneType, SlideContent, Stage};

fn minimal_stage() -> Stage {
    Stage {
        id: "s1".into(),
        name: "Test".into(),
        description: None,
        created_at: 1,
        updated_at: 1,
        language_directive: None,
        style: None,
        whiteboard: None,
        video_manifest: None,
        agent_ids: None,
        generated_agent_configs: None,
        interactive_mode: None,
        task_engine_mode: None,
    }
}

fn scene_without_rev(id: &str) -> Scene {
    Scene {
        id: id.into(),
        stage_id: "s1".into(),
        title: "T".into(),
        order: 1,
        content_rev: None,
        scene_type: SceneType::Slide,
        content: SceneContent::Slide(SlideContent {
            schema_version: None,
            canvas: Box::new(Slide {
                id: "c1".into(),
                viewport_size: 1280.0,
                viewport_ratio: 1.6,
                theme: SlideTheme {
                    background_color: "#fff".into(),
                    theme_colors: vec![],
                    font_color: "#333".into(),
                    font_name: "Arial".into(),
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
            }),
        }),
        actions: None,
        whiteboards: None,
        multi_agent: None,
        created_at: None,
        updated_at: None,
    }
}

#[test]
fn defaults_missing_content_rev() {
    let stage = minimal_stage();
    let scenes = vec![scene_without_rev("sc1")];
    let (_, norm_scenes, report) = normalize_stage(&stage, &scenes);
    assert_eq!(norm_scenes[0].content_rev, Some(0));
    assert_eq!(report.entries.len(), 1);
    assert_eq!(report.entries[0].code, "normalize.default_content_rev");
}

#[test]
fn preserves_existing_content_rev() {
    let stage = minimal_stage();
    let mut scenes = vec![scene_without_rev("sc1")];
    scenes[0].content_rev = Some(5);
    let (_, norm_scenes, report) = normalize_stage(&stage, &scenes);
    assert_eq!(norm_scenes[0].content_rev, Some(5));
    assert!(report.entries.is_empty());
}

#[test]
fn normalize_is_idempotent() {
    let stage = minimal_stage();
    let scenes = vec![scene_without_rev("sc1")];
    let (s1, c1, _r1) = normalize_stage(&stage, &scenes);
    let (s2, c2, r2) = normalize_stage(&s1, &c1);
    assert_eq!(s1, s2);
    assert_eq!(c1, c2);
    // Second pass should produce no new entries
    assert!(r2.entries.is_empty());
}

#[test]
fn normalize_scene_single() {
    let scene = scene_without_rev("sc1");
    let (norm, report) = normalize_scene(&scene);
    assert_eq!(norm.content_rev, Some(0));
    assert_eq!(report.entries.len(), 1);
}

#[test]
fn normalize_scene_idempotent() {
    let scene = scene_without_rev("sc1");
    let (n1, _) = normalize_scene(&scene);
    let (n2, r2) = normalize_scene(&n1);
    assert_eq!(n1, n2);
    assert!(r2.entries.is_empty());
}

#[test]
fn normalize_does_not_mutate_input() {
    let stage = minimal_stage();
    let scenes = vec![scene_without_rev("sc1")];
    let original_rev = scenes[0].content_rev;
    let _ = normalize_stage(&stage, &scenes);
    assert_eq!(scenes[0].content_rev, original_rev);
}
