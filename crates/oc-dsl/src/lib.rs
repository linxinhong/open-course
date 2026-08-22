//! Course DSL contract: `Stage` / `Scene` / `Action` document types aligned
//! with the `@openmaic/dsl` JSON Schema (v0.7.0, MIT), plus the pure
//! validate / normalize / migrate function families.
//!
//! Boundary: no IO, no async. Dependency whitelist is
//! serde / serde_json / thiserror — see workspace `AGENTS.md` invariant 1,
//! enforced by `tools/check-dsl-deps.sh`.

pub mod action;
pub mod course;
pub mod error;
pub mod migrate;
pub mod normalize;
pub mod slides;
pub mod stage;
pub mod validate;
pub mod version;

pub use action::{
    is_action_type, Action, DiscussionAction, LaserAction, PercentageGeometry, PlayVideoAction,
    SpeechAction, SpotlightAction, WbClearAction, WbCloseAction, WbDeleteAction, WbDrawChartAction,
    WbDrawCodeAction, WbDrawLatexAction, WbDrawLineAction, WbDrawShapeAction, WbDrawTableAction,
    WbDrawTextAction, WbEditCodeAction, WbEditOperation, WbLineEndpoint, WbLineStyle, WbOpenAction,
    WbOutline, WbShapeKind, WbTableTheme, WidgetAnnotationAction, WidgetHighlightAction,
    WidgetRevealAction, WidgetSetStateAction, ACTION_TYPES, FIRE_AND_FORGET_ACTIONS,
    SLIDE_ONLY_ACTIONS, SYNC_ACTIONS,
};
pub use course::Course;
pub use error::{
    CompatEntry, CompatibilityReport, MigrationError, ValidationIssue, ValidationResult,
    VersionError,
};
pub use migrate::{doc_needs_migration, migrate_scene_json, migrate_stage_json};
pub use normalize::{normalize_scene, normalize_stage};
pub use slides::{
    is_ppt_element_type, AnimationTrigger, AnimationType, ChartData, ChartOptions, ChartType,
    CodeLine, ElementLinkType, ElementTypes, Gradient, GradientColor, GradientType,
    ImageClipDataRange, ImageElementClip, ImageElementFilters, ImageType, LinePoint, LineStyleType,
    PPTAnimation, PPTAudioElement, PPTBaseElement, PPTChartElement, PPTCodeElement, PPTElement,
    PPTElementLink, PPTElementOutline, PPTElementShadow, PPTImageElement, PPTLatexElement,
    PPTLineElement, PPTShapeElement, PPTTableElement, PPTTextElement, PPTVideoElement, SectionTag,
    ShapePathFormulasKeys, ShapeText, ShapeTextAlign, Slide, SlideBackground, SlideBackgroundImage,
    SlideBackgroundImageSize, SlideBackgroundType, SlideTemplate, SlideTheme, SlideType, TableCell,
    TableCellBorder, TableCellBorders, TableCellStyle, TableTheme, TextAlign, TextType,
    TurningMode, VAlign, PPT_ELEMENT_TYPES,
};
pub use stage::{
    is_scene_type, AgentVoiceConfig, GeneratedAgentConfig, MultiAgentConfig, QuizContent,
    QuizOption, QuizQuestion, QuizQuestionType, Scene, SceneContent, SceneType, SlideContent,
    Stage, StageMode, VideoEntryType, VideoManifest, VideoManifestEntry, VoiceDesign, Whiteboard,
    SCENE_TYPES,
};
pub use validate::{
    validate_action, validate_course, validate_scene, validate_scenes, validate_stage,
};
pub use version::{
    compare_versions, dsl_version_of, is_well_formed_dsl_version, migrate, migrate_runtime,
    needs_migration, needs_runtime_migration, runtime_dsl_version_of, DSL_MIGRATIONS, DSL_VERSION,
    DSL_VERSION_KEY, INITIAL_DSL_VERSION, INITIAL_RUNTIME_DSL_VERSION, RUNTIME_DSL_MIGRATIONS,
    RUNTIME_DSL_VERSION, RUNTIME_DSL_VERSION_KEY, UNVERSIONED_DSL_VERSION,
};
