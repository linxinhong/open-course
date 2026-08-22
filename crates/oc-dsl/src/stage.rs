//! Stage / Scene / SceneContent — the universal lesson-skeleton contract.
//!
//! Ported from `@openmaic/dsl` `src/stage.ts` (v0.7.0, MIT). `Stage` is the
//! top-level course container; a per-page `Scene` carries a `content` that is a
//! discriminated union of the universal content kinds. The scene-level `type`
//! discriminant is *bound* to its `content` — a slide-typed scene must carry
//! `SlideContent`, a quiz-typed scene `QuizContent` — an invariant enforced by
//! the (future) `validate*` family.
//!
//! MVP scope: `SlideContent` and `QuizContent` are implemented. Interactive and
//! PBL content kinds are contract-owned but land in a later card; a scene whose
//! content uses them currently fails typed deserialization (raw bytes survive
//! untouched at the `oc-format` layer).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::action::Action;
use crate::slides::Slide;

/// Every scene kind owned by the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SceneType {
    Slide,
    Quiz,
    Interactive,
    Pbl,
}

/// Frozen set of every valid [`SceneType`].
pub const SCENE_TYPES: &[&str] = &["slide", "quiz", "interactive", "pbl"];

/// Narrow a string to a valid [`SceneType`].
pub fn is_scene_type(value: &str) -> bool {
    SCENE_TYPES.contains(&value)
}

/// Lifecycle / interaction mode a [`Stage`] can be operated in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StageMode {
    Autonomous,
    Playback,
    Edit,
}

/// A whiteboard slide: a [`Slide`] minus the fields that only make sense on a
/// primary canvas (`theme`, `turningMode`, `sectionTag`, `type`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Whiteboard {
    pub id: String,
    pub viewport_size: f64,
    pub viewport_ratio: f64,
    pub elements: Vec<crate::slides::PPTElement>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background: Option<crate::slides::SlideBackground>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animations: Option<Vec<crate::slides::PPTAnimation>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub script: Option<String>,
}

/// Video manifest entry flavor (always `video`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoEntryType {
    Video,
}

/// A generated-video manifest entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoManifestEntry {
    #[serde(rename = "type")]
    pub r#type: VideoEntryType,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aspect_ratio: Option<String>,
}

/// Generated video requests keyed by the mediaRef used by `PPTVideoElement`.
pub type VideoManifest = BTreeMap<String, VideoManifestEntry>;

/// Provider-neutral vocal identity for an agent — a 3-layer recipe consumed by
/// TTS integrations.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceDesign {
    /// gender / age / role
    pub identity: String,
    /// pitch / vocal quality
    pub texture: String,
    /// emotion / pace
    pub delivery: String,
}

/// A concrete TTS voice binding for an agent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentVoiceConfig {
    pub provider_id: String,
    pub voice_id: String,
}

/// Server-generated agent configuration, embedded in the persisted stage so
/// clients can hydrate the agent registry without external pre-population.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedAgentConfig {
    pub id: String,
    pub name: String,
    pub role: String,
    pub persona: String,
    pub avatar: String,
    pub color: String,
    pub priority: i64,
    /// Bound TTS voice, when the generation pipeline selected one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_config: Option<AgentVoiceConfig>,
    /// 3-layer vocal descriptor for automatic voice synthesis/registration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice_design: Option<VoiceDesign>,
}

/// Multi-agent discussion configuration for a single scene.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MultiAgentConfig {
    /// Enable multi-agent for this scene.
    pub enabled: bool,
    /// Which agents to include (from the registry).
    pub agent_ids: Vec<String>,
    /// Optional custom director instructions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub director_prompt: Option<String>,
}

/// Stage — the entire classroom/course.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Stage {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_directive: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whiteboard: Option<Vec<Whiteboard>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_manifest: Option<VideoManifest>,
    /// Agent ids selected when this classroom was created.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_agent_configs: Option<Vec<GeneratedAgentConfig>>,
    /// True when generated with Interactive Mode enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interactive_mode: Option<bool>,
    /// True when generated with the vocational Task Engine path enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_engine_mode: Option<bool>,
}

/// Slide content — PPTist canvas data.
///
/// `schema_version` tags the on-disk shape of this content so future schema
/// changes can ship behind a migration step; optional for backward
/// compatibility (legacy data lacks it).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlideContent {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<i64>,
    /// Boxed so the `SceneContent` union stays small (the canvas is the one
    /// large payload); serde flattens the box, so the wire shape is unchanged.
    pub canvas: Box<Slide>,
}

/// A single quiz option.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizOption {
    /// Display text.
    pub label: String,
    /// Selection key: "A", "B", "C", "D".
    pub value: String,
}

/// Quiz question flavor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuizQuestionType {
    Single,
    Multiple,
    ShortAnswer,
}

/// A single quiz question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizQuestion {
    pub id: String,
    #[serde(rename = "type")]
    pub question_type: QuizQuestionType,
    pub question: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<QuizOption>>,
    /// Correct answer values: `["A"]`, `["A","C"]`, or `undefined` for text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer: Option<Vec<String>>,
    /// Explanation shown after grading.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub analysis: Option<String>,
    /// Grading guidance for text questions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_prompt: Option<String>,
    /// Whether auto-grading is possible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_answer: Option<bool>,
    /// Points per question (default 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i64>,
}

/// Quiz content — React component props/data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuizContent {
    pub questions: Vec<QuizQuestion>,
}

/// The universal scene-content union. The `type` discriminant is bound to the
/// content shape: a slide-typed scene carries [`SlideContent`], a quiz-typed
/// scene [`QuizContent`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum SceneContent {
    Slide(SlideContent),
    Quiz(QuizContent),
}

/// Scene — a single page/scene in the course.
///
/// The scene-level `type` discriminant is bound to its `content` (enforced by
/// the future `validate*` family): consumers branch on `scene_type` and then
/// read `content` as the matching shape.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    pub id: String,
    /// Id of the parent stage (for data integrity checks).
    pub stage_id: String,
    pub title: String,
    /// Display order.
    pub order: i64,
    /// Content revision of this scene. Bumped each time prepare regenerates the
    /// scene so runtime records stay interpretable across content updates
    /// (`docs/design.md` §4.4). Wire name is `contentRev`. Absent on documents
    /// written before the revision field existed; the `normalize` family is
    /// responsible for defaulting it. Range/behaviour are pinned by tests.
    #[serde(rename = "contentRev", skip_serializing_if = "Option::is_none")]
    pub content_rev: Option<i64>,
    #[serde(rename = "type")]
    pub scene_type: SceneType,
    pub content: SceneContent,
    /// Actions to execute during playback (app-injected).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<Action>>,
    /// Whiteboards to explain deeply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whiteboards: Option<Vec<Whiteboard>>,
    /// Multi-agent discussion configuration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub multi_agent: Option<MultiAgentConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<i64>,
}
