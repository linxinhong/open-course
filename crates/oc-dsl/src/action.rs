//! Action — the universal playback verb contract.
//!
//! Ported from `@openmaic/dsl` `src/action.ts` (v0.7.0, MIT). Actions are the
//! sole mechanism for agents to drive a presentation: fire-and-forget visual
//! effects (`spotlight`, `laser`) and synchronous actions that must complete
//! before the next one runs (`speech`, the `wb_*` whiteboard family,
//! `play_video`, `discussion`, the `widget_*` interaction actions).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::slides::{ChartData, ChartType};

/// Base fields shared by every action.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionBase {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Spotlight — focus on a single element, dim everything else.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpotlightAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub element_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dim_opacity: Option<f64>,
}

/// Laser — point at an element with a laser effect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaserAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub element_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Speech — teacher narration (waits for TTS to finish).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub text: String,
    /// Asset reference for narration audio (may be a legacy TTS-derived id).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_id: Option<String>,
    /// Prevent legacy derived-id fallback after an edit invalidates narration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_invalidated: Option<bool>,
    /// Deprecated transitional server-provided playback URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
}

/// Open whiteboard (waits for animation).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbOpenAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Draw text on whiteboard (waits for render).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDrawTextAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    /// HTML string or plain text.
    pub content: String,
    pub x: f64,
    pub y: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Whiteboard shape kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WbShapeKind {
    Rectangle,
    Circle,
    Triangle,
}

/// Draw shape on whiteboard (waits for render).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDrawShapeAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    pub shape: WbShapeKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fill_color: Option<String>,
}

/// Draw chart on whiteboard (waits for render).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDrawChartAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    pub chart_type: ChartType,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub data: ChartData,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme_colors: Option<Vec<String>>,
}

/// Draw LaTeX formula on whiteboard (waits for render).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDrawLatexAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    pub latex: String,
    pub x: f64,
    pub y: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

/// Whiteboard table outline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbOutline {
    pub width: f64,
    pub style: String,
    pub color: String,
}

/// Whiteboard table theme.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbTableTheme {
    pub color: String,
}

/// Draw table on whiteboard (waits for render).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDrawTableAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// Simplified 2D string array, first row is header.
    pub data: Vec<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outline: Option<WbOutline>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub theme: Option<WbTableTheme>,
}

/// Whiteboard line style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WbLineStyle {
    Solid,
    Dashed,
}

/// Whiteboard line endpoint marker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WbLineEndpoint {
    #[serde(rename = "")]
    Empty,
    #[serde(rename = "arrow")]
    Arrow,
}

/// Draw line/arrow on whiteboard (waits for render).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDrawLineAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<WbLineStyle>,
    /// Endpoint markers, default `["", ""]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<[WbLineEndpoint; 2]>,
}

/// Clear all whiteboard elements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbClearAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Delete a specific whiteboard element by id.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDeleteAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub element_id: String,
}

/// Close whiteboard (waits for animation).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbCloseAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Draw code block on whiteboard (waits for typing animation).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbDrawCodeAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub element_id: Option<String>,
    pub language: String,
    /// Raw code text, lines separated by `\n`.
    pub code: String,
    pub x: f64,
    pub y: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub width: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub height: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
}

/// Whiteboard code edit operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WbEditOperation {
    InsertAfter,
    InsertBefore,
    DeleteLines,
    ReplaceLines,
}

/// Edit code block on whiteboard (line-level operations).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WbEditCodeAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Target code block id.
    pub element_id: String,
    pub operation: WbEditOperation,
    /// Reference line id for insert operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_id: Option<String>,
    /// Target line ids for delete/replace operations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line_ids: Option<Vec<String>>,
    /// New content for insert/replace, lines separated by `\n`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Play video — start playback of a video element on the slide.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayVideoAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub element_id: String,
}

/// Discussion — trigger a roundtable discussion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscussionAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub topic: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_id: Option<String>,
}

/// Widget Highlight — highlight an element in a widget iframe.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetHighlightAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// CSS selector or element id in the iframe.
    pub target: String,
    /// Speech text to accompany the highlight.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Widget SetState — set widget state (e.g. simulation variables).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetSetStateAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub state: Map<String, Value>,
    /// Speech text to accompany the state change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Widget Annotation — add a floating annotation to an element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetAnnotationAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// Widget Reveal — reveal hidden content in a widget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WidgetRevealAction {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
}

/// The `Action` union — every playback verb the contract owns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Action {
    #[serde(rename = "spotlight")]
    Spotlight(SpotlightAction),
    #[serde(rename = "laser")]
    Laser(LaserAction),
    #[serde(rename = "speech")]
    Speech(SpeechAction),
    #[serde(rename = "wb_open")]
    WbOpen(WbOpenAction),
    #[serde(rename = "wb_draw_text")]
    WbDrawText(WbDrawTextAction),
    #[serde(rename = "wb_draw_shape")]
    WbDrawShape(WbDrawShapeAction),
    #[serde(rename = "wb_draw_chart")]
    WbDrawChart(WbDrawChartAction),
    #[serde(rename = "wb_draw_latex")]
    WbDrawLatex(WbDrawLatexAction),
    #[serde(rename = "wb_draw_table")]
    WbDrawTable(WbDrawTableAction),
    #[serde(rename = "wb_draw_line")]
    WbDrawLine(WbDrawLineAction),
    #[serde(rename = "wb_draw_code")]
    WbDrawCode(WbDrawCodeAction),
    #[serde(rename = "wb_edit_code")]
    WbEditCode(WbEditCodeAction),
    #[serde(rename = "wb_clear")]
    WbClear(WbClearAction),
    #[serde(rename = "wb_delete")]
    WbDelete(WbDeleteAction),
    #[serde(rename = "wb_close")]
    WbClose(WbCloseAction),
    #[serde(rename = "play_video")]
    PlayVideo(PlayVideoAction),
    #[serde(rename = "discussion")]
    Discussion(DiscussionAction),
    #[serde(rename = "widget_highlight")]
    WidgetHighlight(WidgetHighlightAction),
    #[serde(rename = "widget_setState")]
    WidgetSetState(WidgetSetStateAction),
    #[serde(rename = "widget_annotation")]
    WidgetAnnotation(WidgetAnnotationAction),
    #[serde(rename = "widget_reveal")]
    WidgetReveal(WidgetRevealAction),
}

/// Action types that fire immediately without blocking.
pub const FIRE_AND_FORGET_ACTIONS: &[&str] = &["spotlight", "laser"];

/// Action types that only work on slide scenes (require slide canvas elements).
pub const SLIDE_ONLY_ACTIONS: &[&str] = &["spotlight", "laser"];

/// Action types that must complete before the next action runs.
pub const SYNC_ACTIONS: &[&str] = &[
    "speech",
    "play_video",
    "wb_open",
    "wb_draw_text",
    "wb_draw_shape",
    "wb_draw_chart",
    "wb_draw_latex",
    "wb_draw_table",
    "wb_draw_line",
    "wb_draw_code",
    "wb_edit_code",
    "wb_clear",
    "wb_delete",
    "wb_close",
    "discussion",
    "widget_highlight",
    "widget_setState",
    "widget_annotation",
    "widget_reveal",
];

/// Every valid action type discriminant.
pub const ACTION_TYPES: &[&str] = &[
    "spotlight",
    "laser",
    "play_video",
    "speech",
    "wb_open",
    "wb_draw_text",
    "wb_draw_shape",
    "wb_draw_chart",
    "wb_draw_latex",
    "wb_draw_table",
    "wb_draw_line",
    "wb_draw_code",
    "wb_edit_code",
    "wb_clear",
    "wb_delete",
    "wb_close",
    "discussion",
    "widget_highlight",
    "widget_setState",
    "widget_annotation",
    "widget_reveal",
];

/// Narrow a string to a valid action type discriminant.
pub fn is_action_type(value: &str) -> bool {
    ACTION_TYPES.contains(&value)
}

/// Percentage-based geometry (0-100 coordinate system), used by
/// spotlight/laser overlays for responsive positioning.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PercentageGeometry {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub center_x: f64,
    pub center_y: f64,
}
