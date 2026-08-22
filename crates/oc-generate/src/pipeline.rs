//! Deterministic course generation pipeline over a [`TextProvider`].

use serde::Deserialize;
use thiserror::Error;

use oc_dsl::{validate_scene, Course, Scene, Stage};

use crate::provider::{GenerationRequest, ProviderError, TextProvider};

const MAX_OUTPUT_BYTES: usize = 256 * 1024;
const DEFAULT_REPAIR_ATTEMPTS: u8 = 1;

/// Input and deterministic controls for one course-generation run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseGenerationRequest {
    /// The subject to teach.
    pub topic: String,
    /// Maximum repairs after an invalid response for each phase.
    pub max_repair_attempts: u8,
}

impl CourseGenerationRequest {
    /// Create a request using the bounded default repair policy.
    pub fn new(topic: impl Into<String>) -> Result<Self, PipelineError> {
        let topic = topic.into();
        if topic.trim().is_empty() {
            return Err(PipelineError::EmptyTopic);
        }
        Ok(Self {
            topic,
            max_repair_attempts: DEFAULT_REPAIR_ATTEMPTS,
        })
    }
}

/// A prompt actually submitted to the provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptSnapshot {
    pub phase: GenerationPhase,
    pub prompt: String,
}

/// Coarse diagnostic state emitted in deterministic order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationPhase {
    Outline,
    Scene,
    Repair,
}

/// One observable pipeline event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationEvent {
    pub phase: GenerationPhase,
    pub attempt: u8,
}

/// Successful output with reproducibility artefacts.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedCourse {
    pub course: Course,
    pub prompts: Vec<PromptSnapshot>,
    pub events: Vec<GenerationEvent>,
}
/// Successful single-scene regeneration output.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedScene {
    pub scene: Scene,
    pub prompts: Vec<PromptSnapshot>,
    pub events: Vec<GenerationEvent>,
}

/// Pipeline failures deliberately omit model response and prompt contents.
#[derive(Debug, Error)]
pub enum PipelineError {
    #[error("oc-generate: topic must not be empty")]
    EmptyTopic,
    #[error("oc-generate: provider failed during {phase:?}")]
    Provider {
        phase: GenerationPhase,
        #[source]
        source: ProviderError,
    },
    #[error(
        "oc-generate: {phase:?} response was not valid course JSON after {attempts} attempt(s)"
    )]
    InvalidResponse {
        phase: GenerationPhase,
        attempts: u8,
    },
    #[error("oc-generate: generated course failed DSL validation after {attempts} attempt(s)")]
    InvalidCourse { attempts: u8 },
    #[error("oc-generate: scene {scene_id:?} was not found")]
    SceneNotFound { scene_id: String },
}

/// Explicit, finite course generation state machine.
pub struct CourseGenerator<P> {
    provider: P,
}
impl<P> CourseGenerator<P> {
    pub fn new(provider: P) -> Self {
        Self { provider }
    }
}

#[derive(Deserialize)]
struct Outline {
    stage: Stage,
    scenes: Vec<OutlineScene>,
}
#[derive(Deserialize)]
struct OutlineScene {
    id: String,
    title: String,
    #[serde(rename = "type")]
    scene_type: String,
}

impl<P: TextProvider> CourseGenerator<P> {
    /// Generate every outlined scene and validate the resulting aggregate.
    pub fn generate(
        &self,
        input: &CourseGenerationRequest,
    ) -> Result<GeneratedCourse, PipelineError> {
        if input.topic.trim().is_empty() {
            return Err(PipelineError::EmptyTopic);
        }
        let mut prompts = Vec::new();
        let mut events = Vec::new();
        let outline: Outline = self.call_json(
            GenerationPhase::Outline,
            format!("Create course outline JSON for topic: {}", input.topic),
            input.max_repair_attempts,
            &mut prompts,
            &mut events,
        )?;
        let mut scenes = Vec::new();
        for item in outline.scenes {
            let scene = self.call_scene(
                GenerationPhase::Scene,
                format!(
                    "Create {} scene JSON id={} stageId={} title={}",
                    item.scene_type, item.id, outline.stage.id, item.title
                ),
                input.max_repair_attempts,
                &mut prompts,
                &mut events,
            )?;
            scenes.push(scene);
        }
        let course = Course::new(outline.stage, scenes);
        if !course.validate().valid {
            return Err(PipelineError::InvalidCourse {
                attempts: input.max_repair_attempts + 1,
            });
        }
        Ok(GeneratedCourse {
            course,
            prompts,
            events,
        })
    }

    /// Regenerate one scene without mutating the caller's course aggregate.
    pub fn regenerate_scene(
        &self,
        scene: &Scene,
        max_repair_attempts: u8,
    ) -> Result<GeneratedScene, PipelineError> {
        let mut prompts = Vec::new();
        let mut events = Vec::new();
        let mut regenerated = self.call_scene(
            GenerationPhase::Scene,
            format!(
                "Regenerate scene JSON id={} stageId={} title={}",
                scene.id, scene.stage_id, scene.title
            ),
            max_repair_attempts,
            &mut prompts,
            &mut events,
        )?;
        regenerated.id = scene.id.clone();
        regenerated.stage_id = scene.stage_id.clone();
        regenerated.order = scene.order;
        regenerated.content_rev = Some(scene.content_rev.unwrap_or(0) + 1);
        if !validate_scene(&regenerated).valid {
            return Err(PipelineError::InvalidCourse {
                attempts: max_repair_attempts + 1,
            });
        }
        Ok(GeneratedScene {
            scene: regenerated,
            prompts,
            events,
        })
    }

    fn call_scene(
        &self,
        phase: GenerationPhase,
        prompt: String,
        repairs: u8,
        prompts: &mut Vec<PromptSnapshot>,
        events: &mut Vec<GenerationEvent>,
    ) -> Result<Scene, PipelineError> {
        for attempt in 0..=repairs {
            let phase_now = if attempt == 0 {
                phase
            } else {
                GenerationPhase::Repair
            };
            prompts.push(PromptSnapshot {
                phase: phase_now,
                prompt: prompt.clone(),
            });
            events.push(GenerationEvent {
                phase: phase_now,
                attempt,
            });
            let response = self
                .provider
                .complete(
                    &GenerationRequest::new(prompt.clone(), MAX_OUTPUT_BYTES)
                        .expect("constant is valid"),
                )
                .map_err(|source| PipelineError::Provider {
                    phase: phase_now,
                    source,
                })?;
            if let Ok(scene) = serde_json::from_str::<Scene>(&response.text) {
                if validate_scene(&scene).valid {
                    return Ok(scene);
                }
            }
        }
        Err(PipelineError::InvalidResponse {
            phase,
            attempts: repairs + 1,
        })
    }

    fn call_json<T: serde::de::DeserializeOwned>(
        &self,
        phase: GenerationPhase,
        prompt: String,
        repairs: u8,
        prompts: &mut Vec<PromptSnapshot>,
        events: &mut Vec<GenerationEvent>,
    ) -> Result<T, PipelineError> {
        for attempt in 0..=repairs {
            let phase_now = if attempt == 0 {
                phase
            } else {
                GenerationPhase::Repair
            };
            prompts.push(PromptSnapshot {
                phase: phase_now,
                prompt: prompt.clone(),
            });
            events.push(GenerationEvent {
                phase: phase_now,
                attempt,
            });
            let response = self
                .provider
                .complete(
                    &GenerationRequest::new(prompt.clone(), MAX_OUTPUT_BYTES)
                        .expect("constant is valid"),
                )
                .map_err(|source| PipelineError::Provider {
                    phase: phase_now,
                    source,
                })?;
            if let Ok(value) = serde_json::from_str(&response.text) {
                return Ok(value);
            }
        }
        Err(PipelineError::InvalidResponse {
            phase,
            attempts: repairs + 1,
        })
    }
}
