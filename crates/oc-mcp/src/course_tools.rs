//! Deterministic, Agent-owned course authoring tools.

use std::collections::HashSet;

use oc_dsl::{validate_scene, validate_stage, Course, Scene, Stage, ValidationIssue};
use oc_format::{Container, Manifest, ManifestChange};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Stable authoring tools exposed to CLI and MCP transports.
pub const M1_TOOL_NAMES: [&str; 4] = [
    "course_create",
    "course_get",
    "course_apply",
    "course_validate",
];

/// Read selector that keeps Agent context intentionally bounded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CourseGetRequest {
    Outline,
    Stage,
    Scenes(Vec<String>),
}

/// A compact scene record used by outline reads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SceneOutline {
    pub id: String,
    pub title: String,
    pub order: i64,
    pub content_rev: Option<i64>,
}

/// Read result for exactly one selector.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum CourseGetResult {
    Outline {
        title: String,
        revision: u64,
        scenes: Vec<SceneOutline>,
    },
    Stage {
        stage: Stage,
    },
    Scenes {
        scenes: Vec<Scene>,
    },
}

/// One operation in an all-or-nothing authoring batch.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum CourseOperation {
    AddScene {
        scene: Scene,
    },
    ReplaceScene {
        #[serde(rename = "sceneId", alias = "scene_id")]
        scene_id: String,
        scene: Scene,
    },
}

impl CourseOperation {
    fn target_id(&self) -> &str {
        match self {
            Self::AddScene { scene } => &scene.id,
            Self::ReplaceScene { scene_id, .. } => scene_id,
        }
    }
}

/// Stable, repairable issue returned to an Agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CourseIssue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_index: Option<usize>,
    pub code: String,
    pub path: String,
    pub message: String,
}

/// Structured validation result for a loaded course.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CourseValidation {
    pub valid: bool,
    pub issues: Vec<CourseIssue>,
}

/// Side-effect-free command for creating a course container.
#[derive(Debug, Clone)]
pub struct CreateCourseCommand {
    stage: Stage,
}

impl CreateCourseCommand {
    pub fn apply(self) -> Result<Container, CourseToolError> {
        let mut manifest = Manifest::new(self.stage.name.clone(), oc_dsl::DSL_VERSION);
        manifest.description = self.stage.description.clone();
        Container::from_course(manifest, &Course::new(self.stage, Vec::new()))
            .map_err(CourseToolError::Format)
    }
}

/// Side-effect-free command for applying one validated authoring batch.
#[derive(Debug, Clone)]
pub struct ApplyCourseCommand {
    container: Container,
    scenes: Vec<Scene>,
    changes: Vec<ManifestChange>,
}

impl ApplyCourseCommand {
    pub fn apply(mut self) -> Result<Container, CourseToolError> {
        for scene in &self.scenes {
            self.container
                .set_scene(scene)
                .map_err(CourseToolError::Format)?;
        }
        let mut manifest = self.container.manifest().clone();
        manifest.revision = manifest.revision.saturating_add(1);
        manifest.changes.append(&mut self.changes);
        self.container
            .set_manifest(manifest)
            .map_err(CourseToolError::Format)?;
        self.container.save().map_err(CourseToolError::Format)?;
        Ok(self.container)
    }
}

/// Failures from deterministic authoring tools.
#[derive(Debug, Error)]
pub enum CourseToolError {
    #[error("oc-mcp: stage failed validation")]
    InvalidStage { issues: Vec<CourseIssue> },
    #[error("oc-mcp: course operation batch failed validation")]
    InvalidOperations { issues: Vec<CourseIssue> },
    #[error("oc-mcp: container is not writable by this format version")]
    NotWritable,
    #[error("oc-mcp: container operation failed")]
    Format(#[source] oc_format::FormatError),
}

/// Transport-free authoring façade. It never calls a model or mutates input.
#[derive(Debug, Clone, Copy, Default)]
pub struct CourseTools;

impl CourseTools {
    pub fn new() -> Self {
        Self
    }

    pub fn course_create(&self, stage: Stage) -> Result<CreateCourseCommand, CourseToolError> {
        let result = validate_stage(&stage);
        if !result.valid {
            return Err(CourseToolError::InvalidStage {
                issues: result
                    .issues
                    .into_iter()
                    .map(|issue| course_issue(None, issue))
                    .collect(),
            });
        }
        Ok(CreateCourseCommand { stage })
    }

    pub fn course_get(
        &self,
        container: &Container,
        request: CourseGetRequest,
    ) -> Result<CourseGetResult, CourseToolError> {
        let course = container.course().map_err(CourseToolError::Format)?;
        match request {
            CourseGetRequest::Outline => Ok(CourseGetResult::Outline {
                title: course.stage.name.clone(),
                revision: container.manifest().revision,
                scenes: course
                    .ordered_scenes()
                    .into_iter()
                    .map(|scene| SceneOutline {
                        id: scene.id.clone(),
                        title: scene.title.clone(),
                        order: scene.order,
                        content_rev: scene.content_rev,
                    })
                    .collect(),
            }),
            CourseGetRequest::Stage => Ok(CourseGetResult::Stage {
                stage: course.stage,
            }),
            CourseGetRequest::Scenes(ids) => {
                let mut issues = Vec::new();
                let mut scenes = Vec::with_capacity(ids.len());
                for (index, id) in ids.iter().enumerate() {
                    match course.scene(id) {
                        Some(scene) => scenes.push(scene.clone()),
                        None => issues.push(CourseIssue {
                            operation_index: Some(index),
                            code: "scene.not_found".into(),
                            path: format!("/sceneIds/{index}"),
                            message: format!("Scene {id:?} was not found"),
                        }),
                    }
                }
                if issues.is_empty() {
                    Ok(CourseGetResult::Scenes { scenes })
                } else {
                    Err(CourseToolError::InvalidOperations { issues })
                }
            }
        }
    }

    pub fn course_apply(
        &self,
        container: &Container,
        operations: Vec<CourseOperation>,
    ) -> Result<ApplyCourseCommand, CourseToolError> {
        if !container.is_writable() {
            return Err(CourseToolError::NotWritable);
        }
        let original = container.course().map_err(CourseToolError::Format)?;
        let mut candidate = original.clone();
        let mut issues = Vec::new();
        let mut seen = HashSet::new();
        let mut changed = Vec::new();
        let mut changes = Vec::new();

        if operations.is_empty() {
            return Err(CourseToolError::InvalidOperations {
                issues: vec![CourseIssue {
                    operation_index: None,
                    code: "operation.empty_batch".into(),
                    path: "/operations".into(),
                    message: "At least one course operation is required".into(),
                }],
            });
        }

        for (index, operation) in operations.into_iter().enumerate() {
            let target_id = operation.target_id().to_string();
            if !seen.insert(target_id.clone()) {
                issues.push(operation_issue(
                    index,
                    "operation.duplicate_target",
                    "/scene",
                    format!("Scene {target_id:?} is targeted more than once"),
                ));
                continue;
            }
            match prepare_operation(&original, &mut candidate, operation, index) {
                Ok((scene, change)) => {
                    changed.push(scene);
                    changes.push(change);
                }
                Err(mut found) => issues.append(&mut found),
            }
        }

        for issue in candidate.validate().issues {
            issues.push(course_issue(None, issue));
        }
        if !issues.is_empty() {
            return Err(CourseToolError::InvalidOperations { issues });
        }
        Ok(ApplyCourseCommand {
            container: container.clone(),
            scenes: changed,
            changes,
        })
    }

    pub fn course_validate(
        &self,
        container: &Container,
    ) -> Result<CourseValidation, CourseToolError> {
        let result = container
            .course()
            .map_err(CourseToolError::Format)?
            .validate();
        Ok(CourseValidation {
            valid: result.valid,
            issues: result
                .issues
                .into_iter()
                .map(|issue| course_issue(None, issue))
                .collect(),
        })
    }
}

fn prepare_operation(
    original: &Course,
    candidate: &mut Course,
    operation: CourseOperation,
    index: usize,
) -> Result<(Scene, ManifestChange), Vec<CourseIssue>> {
    let (scene, kind) = match operation {
        CourseOperation::AddScene { mut scene } => {
            if original.scene(&scene.id).is_some() {
                return Err(vec![operation_issue(
                    index,
                    "scene.already_exists",
                    "/scene/id",
                    format!("Scene {:?} already exists", scene.id),
                )]);
            }
            scene.content_rev = Some(scene.content_rev.unwrap_or(0));
            (scene, "add")
        }
        CourseOperation::ReplaceScene {
            scene_id,
            mut scene,
        } => {
            let Some(existing) = original.scene(&scene_id) else {
                return Err(vec![operation_issue(
                    index,
                    "scene.not_found",
                    "/sceneId",
                    format!("Scene {scene_id:?} was not found"),
                )]);
            };
            if scene.id != scene_id {
                return Err(vec![operation_issue(
                    index,
                    "scene.id_mismatch",
                    "/scene/id",
                    format!("Replacement id {:?} must equal {scene_id:?}", scene.id),
                )]);
            }
            scene.content_rev = Some(existing.content_rev.unwrap_or(0).saturating_add(1));
            (scene, "replace")
        }
    };

    let mut issues = Vec::new();
    if scene.stage_id != candidate.stage.id {
        issues.push(operation_issue(
            index,
            "scene.stage_id_mismatch",
            "/scene/stageId",
            format!(
                "Scene stageId {:?} must equal {:?}",
                scene.stage_id, candidate.stage.id
            ),
        ));
    }
    issues.extend(
        validate_scene(&scene)
            .issues
            .into_iter()
            .map(|issue| operation_course_issue(index, issue)),
    );
    if !issues.is_empty() {
        return Err(issues);
    }

    match candidate.scenes.iter_mut().find(|item| item.id == scene.id) {
        Some(existing) => *existing = scene.clone(),
        None => candidate.scenes.push(scene.clone()),
    }
    let summary = match kind {
        "add" => "scene added by agent",
        "replace" => "scene replaced by agent",
        _ => "scene changed by agent",
    };
    Ok((
        scene.clone(),
        ManifestChange {
            kind: kind.into(),
            scene_id: Some(scene.id),
            summary: summary.into(),
        },
    ))
}

fn course_issue(operation_index: Option<usize>, issue: ValidationIssue) -> CourseIssue {
    CourseIssue {
        operation_index,
        code: issue.code.into(),
        path: issue.path,
        message: issue.message,
    }
}

fn operation_course_issue(index: usize, issue: ValidationIssue) -> CourseIssue {
    CourseIssue {
        operation_index: Some(index),
        code: issue.code.into(),
        path: format!("/operations/{index}/scene{}", issue.path),
        message: issue.message,
    }
}

fn operation_issue(index: usize, code: &str, path: &str, message: String) -> CourseIssue {
    CourseIssue {
        operation_index: Some(index),
        code: code.into(),
        path: format!("/operations/{index}{path}"),
        message,
    }
}
