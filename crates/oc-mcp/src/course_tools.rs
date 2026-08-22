//! Transport-free M1 course tool logic.

use oc_dsl::Course;
use oc_format::{Container, Manifest, ManifestChange};
use oc_generate::pipeline::{
    CourseGenerationRequest, CourseGenerator, GeneratedCourse, PipelineError,
};
use oc_generate::provider::TextProvider;
use thiserror::Error;

/// Stable M1 tool names exposed by the registry.
pub const M1_TOOL_NAMES: [&str; 3] = ["course_create", "course_outline", "course_scene_regenerate"];

/// Read-only course outline returned in display order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CourseOutline {
    pub title: String,
    pub scenes: Vec<SceneOutline>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneOutline {
    pub id: String,
    pub title: String,
    pub order: i64,
}

/// Command produced by a create request; no container is mutated until apply.
#[derive(Debug, Clone, PartialEq)]
pub struct CreateCourseCommand {
    generated: GeneratedCourse,
}
/// Command that replaces exactly one scene in a cloned container on apply.
#[derive(Debug, Clone)]
pub struct RegenerateSceneCommand {
    container: Container,
    scene: oc_dsl::Scene,
    prompts: Vec<String>,
}
impl RegenerateSceneCommand {
    /// Apply atomically to a clone; the supplied source container is untouched.
    pub fn apply(mut self) -> Result<Container, CourseToolError> {
        if !self.container.is_writable() {
            return Err(CourseToolError::NotWritable);
        }
        self.container
            .set_scene(&self.scene)
            .map_err(CourseToolError::Format)?;
        let mut manifest = self.container.manifest().clone();
        manifest.revision += 1;
        manifest.changes.push(ManifestChange {
            kind: "regen".into(),
            scene_id: Some(self.scene.id.clone()),
            summary: "scene regenerated".into(),
        });
        self.container
            .set_manifest(manifest)
            .map_err(CourseToolError::Format)?;
        for (index, prompt) in self.prompts.into_iter().enumerate() {
            self.container
                .set_entry_bytes(
                    &format!("prompts/regen-{}-{index:03}.txt", self.scene.id),
                    prompt.into_bytes(),
                )
                .map_err(CourseToolError::Format)?;
        }
        self.container.save().map_err(CourseToolError::Format)?;
        Ok(self.container)
    }
}
impl CreateCourseCommand {
    /// Materialize a validated container and persist the exact generation prompts.
    pub fn apply(self) -> Result<Container, CourseToolError> {
        let title = self.generated.course.stage.name.clone();
        let mut container = Container::from_course(
            Manifest::new(title, oc_dsl::DSL_VERSION),
            &self.generated.course,
        )
        .map_err(CourseToolError::Format)?;
        for (index, snapshot) in self.generated.prompts.iter().enumerate() {
            container
                .set_entry_bytes(
                    &format!("prompts/{index:03}.txt"),
                    snapshot.prompt.as_bytes().to_vec(),
                )
                .map_err(CourseToolError::Format)?;
        }
        Ok(container)
    }
}

/// Domain errors for the M1 command layer.
#[derive(Debug, Error)]
pub enum CourseToolError {
    #[error("oc-mcp: generation failed")]
    Generation(#[source] PipelineError),
    #[error("oc-mcp: container operation failed")]
    Format(#[source] oc_format::FormatError),
    #[error("oc-mcp: container is not writable by this format version")]
    NotWritable,
    #[error("oc-mcp: scene {scene_id:?} was not found")]
    SceneNotFound { scene_id: String },
}

/// M1 tool façade; provider calls occur only after local request validation.
pub struct CourseTools<P> {
    generator: CourseGenerator<P>,
}
impl<P> CourseTools<P> {
    pub fn new(provider: P) -> Self {
        Self {
            generator: CourseGenerator::new(provider),
        }
    }
}
impl<P: TextProvider> CourseTools<P> {
    /// Validate and prepare a new course without writing or mutating a document.
    pub fn course_create(
        &self,
        topic: impl Into<String>,
    ) -> Result<CreateCourseCommand, CourseToolError> {
        let request = CourseGenerationRequest::new(topic).map_err(CourseToolError::Generation)?;
        self.generator
            .generate(&request)
            .map(|generated| CreateCourseCommand { generated })
            .map_err(CourseToolError::Generation)
    }
    /// Read a stable outline without provider calls or mutations.
    pub fn course_outline(&self, container: &Container) -> Result<CourseOutline, CourseToolError> {
        let course = container.course().map_err(CourseToolError::Format)?;
        Ok(outline_of(&course))
    }
    /// Prepare a scene replacement without modifying the source container.
    pub fn course_scene_regenerate(
        &self,
        container: &Container,
        scene_id: &str,
        max_repairs: u8,
    ) -> Result<RegenerateSceneCommand, CourseToolError> {
        if !container.is_writable() {
            return Err(CourseToolError::NotWritable);
        }
        let source = container
            .course()
            .map_err(CourseToolError::Format)?
            .scene(scene_id)
            .cloned()
            .ok_or_else(|| CourseToolError::SceneNotFound {
                scene_id: scene_id.into(),
            })?;
        let generated = self
            .generator
            .regenerate_scene(&source, max_repairs)
            .map_err(CourseToolError::Generation)?;
        Ok(RegenerateSceneCommand {
            container: container.clone(),
            scene: generated.scene,
            prompts: generated.prompts.into_iter().map(|p| p.prompt).collect(),
        })
    }
}
fn outline_of(course: &Course) -> CourseOutline {
    CourseOutline {
        title: course.stage.name.clone(),
        scenes: course
            .ordered_scenes()
            .into_iter()
            .map(|scene| SceneOutline {
                id: scene.id.clone(),
                title: scene.title.clone(),
                order: scene.order,
            })
            .collect(),
    }
}
