//! Unit tests for the structural validation module.

use super::*;
use crate::action::{
    DiscussionAction, SpeechAction, SpotlightAction, WidgetHighlightAction, WidgetSetStateAction,
};
use crate::slides::{Slide, SlideTheme};
use crate::stage::{
    QuizContent, QuizOption, QuizQuestion, QuizQuestionType, Scene, SceneContent, SceneType,
    SlideContent, Stage,
};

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

fn minimal_slide() -> Slide {
    Slide {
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
    }
}

fn minimal_slide_scene() -> Scene {
    Scene {
        id: "sc1".into(),
        stage_id: "s1".into(),
        title: "Slide 1".into(),
        order: 1,
        content_rev: Some(1),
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

fn minimal_quiz_scene() -> Scene {
    Scene {
        id: "q1".into(),
        stage_id: "s1".into(),
        title: "Quiz 1".into(),
        order: 2,
        content_rev: Some(1),
        scene_type: SceneType::Quiz,
        content: SceneContent::Quiz(QuizContent {
            questions: vec![QuizQuestion {
                id: "q1".into(),
                question_type: QuizQuestionType::Single,
                question: "What?".into(),
                options: Some(vec![QuizOption {
                    label: "A".into(),
                    value: "A".into(),
                }]),
                answer: Some(vec!["A".into()]),
                analysis: None,
                comment_prompt: None,
                has_answer: None,
                points: None,
            }],
        }),
        actions: None,
        whiteboards: None,
        multi_agent: None,
        created_at: None,
        updated_at: None,
    }
}

// ── Stage ──────────────────────────────────────────────────────────────────

#[test]
fn validates_well_formed_stage() {
    let r = validate_stage(&minimal_stage());
    assert!(r.valid);
    assert!(r.issues.is_empty());
}

#[test]
fn flags_empty_stage_id() {
    let mut s = minimal_stage();
    s.id = "".into();
    let r = validate_stage(&s);
    assert!(!r.valid);
    assert!(r.issues.iter().any(|i| i.code == "stage.empty_id"));
}

#[test]
fn flags_empty_stage_name() {
    let mut s = minimal_stage();
    s.name = "".into();
    let r = validate_stage(&s);
    assert!(!r.valid);
    assert!(r.issues.iter().any(|i| i.code == "stage.missing_name"));
}

// ── Scene ──────────────────────────────────────────────────────────────────

#[test]
fn validates_well_formed_slide_scene() {
    let r = validate_scene(&minimal_slide_scene());
    assert!(r.valid, "slide scene should pass: {r:?}");
}

#[test]
fn validates_well_formed_quiz_scene() {
    let r = validate_scene(&minimal_quiz_scene());
    assert!(r.valid, "quiz scene should pass: {r:?}");
}

#[test]
fn flags_empty_scene_id() {
    let mut s = minimal_slide_scene();
    s.id = "".into();
    let r = validate_scene(&s);
    assert!(!r.valid);
    assert!(r.issues.iter().any(|i| i.code == "scene.empty_id"));
}

#[test]
fn flags_empty_stage_id_on_scene() {
    let mut s = minimal_slide_scene();
    s.stage_id = "".into();
    let r = validate_scene(&s);
    assert!(!r.valid);
    assert!(r.issues.iter().any(|i| i.code == "scene.empty_stage_id"));
}

#[test]
fn flags_negative_content_rev() {
    let mut s = minimal_slide_scene();
    s.content_rev = Some(-1);
    let r = validate_scene(&s);
    assert!(!r.valid);
    assert!(r
        .issues
        .iter()
        .any(|i| i.code == "scene.invalid_content_rev"));
}

#[test]
fn flags_type_content_mismatch() {
    let mut s = minimal_slide_scene();
    s.scene_type = SceneType::Quiz;
    // content is still SlideContent
    let r = validate_scene(&s);
    assert!(!r.valid);
    assert!(r
        .issues
        .iter()
        .any(|i| i.code == "scene.type_content_mismatch"));
}

#[test]
fn flags_empty_quiz() {
    let mut s = minimal_quiz_scene();
    if let SceneContent::Quiz(ref mut q) = s.content {
        q.questions = vec![];
    }
    let r = validate_scene(&s);
    assert!(!r.valid);
    assert!(r
        .issues
        .iter()
        .any(|i| i.code == "scene.quiz.empty_questions"));
}

#[test]
fn flags_empty_canvas_id() {
    let mut s = minimal_slide_scene();
    if let SceneContent::Slide(ref mut sc) = s.content {
        sc.canvas.id = "".into();
    }
    let r = validate_scene(&s);
    assert!(!r.valid);
    assert!(r
        .issues
        .iter()
        .any(|i| i.code == "scene.slide.empty_canvas_id"));
}

// ── Action ─────────────────────────────────────────────────────────────────

#[test]
fn validates_well_formed_actions() {
    let actions = vec![
        crate::action::Action::Speech(SpeechAction {
            id: "a1".into(),
            title: None,
            description: None,
            text: "Hello".into(),
            audio_id: None,
            audio_invalidated: None,
            audio_url: None,
            voice: None,
            speed: None,
        }),
        crate::action::Action::Spotlight(SpotlightAction {
            id: "a2".into(),
            title: None,
            description: None,
            element_id: "el1".into(),
            dim_opacity: None,
        }),
    ];
    let mut issues = Vec::new();
    for (i, a) in actions.iter().enumerate() {
        validate_action(a, &mut issues, &format!("/actions/{i}"));
    }
    assert!(issues.is_empty(), "actions should pass: {issues:?}");
}

#[test]
fn flags_action_with_empty_id() {
    let a = crate::action::Action::Speech(SpeechAction {
        id: "".into(),
        title: None,
        description: None,
        text: "Hello".into(),
        audio_id: None,
        audio_invalidated: None,
        audio_url: None,
        voice: None,
        speed: None,
    });
    let mut issues = Vec::new();
    validate_action(&a, &mut issues, "/actions/0");
    assert!(issues.iter().any(|i| i.code == "action.empty_id"));
}

#[test]
fn flags_speech_without_text() {
    let a = crate::action::Action::Speech(SpeechAction {
        id: "a1".into(),
        title: None,
        description: None,
        text: "".into(),
        audio_id: None,
        audio_invalidated: None,
        audio_url: None,
        voice: None,
        speed: None,
    });
    let mut issues = Vec::new();
    validate_action(&a, &mut issues, "/actions/0");
    assert!(issues
        .iter()
        .any(|i| i.code == "action.speech.missing_text"));
}

#[test]
fn flags_spotlight_without_element_id() {
    let a = crate::action::Action::Spotlight(SpotlightAction {
        id: "a1".into(),
        title: None,
        description: None,
        element_id: "".into(),
        dim_opacity: None,
    });
    let mut issues = Vec::new();
    validate_action(&a, &mut issues, "/actions/0");
    assert!(issues
        .iter()
        .any(|i| i.code == "action.spotlight.missing_element_id"));
}

#[test]
fn flags_discussion_without_topic() {
    let a = crate::action::Action::Discussion(DiscussionAction {
        id: "a1".into(),
        title: None,
        description: None,
        topic: "".into(),
        prompt: None,
        agent_id: None,
    });
    let mut issues = Vec::new();
    validate_action(&a, &mut issues, "/actions/0");
    assert!(issues
        .iter()
        .any(|i| i.code == "action.discussion.missing_topic"));
}

#[test]
fn flags_widget_set_state_with_empty_state() {
    let a = crate::action::Action::WidgetSetState(WidgetSetStateAction {
        id: "a1".into(),
        title: None,
        description: None,
        state: serde_json::Map::new(),
        content: None,
    });
    let mut issues = Vec::new();
    validate_action(&a, &mut issues, "/actions/0");
    assert!(issues
        .iter()
        .any(|i| i.code == "action.widget_set_state.empty_state"));
}

#[test]
fn flags_widget_highlight_without_target() {
    let a = crate::action::Action::WidgetHighlight(WidgetHighlightAction {
        id: "a1".into(),
        title: None,
        description: None,
        target: "".into(),
        content: None,
    });
    let mut issues = Vec::new();
    validate_action(&a, &mut issues, "/actions/0");
    assert!(issues
        .iter()
        .any(|i| i.code == "action.widget_highlight.missing_target"));
}

// ── Cross-scene ────────────────────────────────────────────────────────────

#[test]
fn flags_duplicate_scene_ids() {
    let scenes = vec![minimal_slide_scene(), minimal_slide_scene()];
    let r = validate_scenes(&scenes);
    assert!(!r.valid);
    assert!(r.issues.iter().any(|i| i.code == "scenes.duplicate_id"));
}

#[test]
fn validates_unique_scene_ids() {
    let mut s2 = minimal_slide_scene();
    s2.id = "sc2".into();
    let scenes = vec![minimal_slide_scene(), s2];
    let r = validate_scenes(&scenes);
    assert!(r.valid, "unique scenes should pass: {r:?}");
}

#[test]
fn multiple_issues_collected() {
    let mut s = minimal_slide_scene();
    s.id = "".into();
    s.stage_id = "".into();
    s.content_rev = Some(-5);
    let r = validate_scene(&s);
    assert!(!r.valid);
    assert!(
        r.issues.len() >= 3,
        "should collect at least 3 issues: {r:?}"
    );
}

#[test]
fn issue_order_is_stable() {
    let mut s = minimal_slide_scene();
    s.id = "".into();
    s.stage_id = "".into();
    let r1 = validate_scene(&s);
    let r2 = validate_scene(&s);
    assert_eq!(r1.issues.len(), r2.issues.len());
    for (a, b) in r1.issues.iter().zip(r2.issues.iter()) {
        assert_eq!(a.code, b.code);
        assert_eq!(a.path, b.path);
    }
}
