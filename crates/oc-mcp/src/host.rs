//! Stdio file host: the `CourseToolHandler` bridge between MCP tool calls
//! and a target `.cr` file.
//!
//! The host owns no business rules - it loads a course snapshot, delegates
//! to the M1 [`CourseTools`] (which validate first and return commands),
//! applies the command, and persists the result atomically (temp file +
//! rename in the target's directory, so a failed save can never leave a
//! half-written `.cr`). Tool failures surface as in-band structured
//! errors; the target file is only ever touched by a fully validated
//! command.

use std::path::{Path, PathBuf};

use oc_dsl::Stage;
use oc_format::Container;

use crate::course_tools::{
    CourseGetRequest, CourseGetResult, CourseOperation, CourseToolError, CourseTools,
    CourseValidation,
};
use crate::server::{CourseApplyOutcome, CourseCreateOutcome, CourseToolHandler, ToolCallFailure};

/// Handler bound to one target `.cr` path.
#[derive(Debug, Clone)]
pub struct FileHost {
    target: PathBuf,
}

impl FileHost {
    /// Bind the host to a target path. The file need not exist yet:
    /// `course_create` will create it, and every other tool reports a
    /// structured load failure until then.
    pub fn new(target: impl Into<PathBuf>) -> Self {
        Self {
            target: target.into(),
        }
    }

    /// The bound target path.
    pub fn target(&self) -> &Path {
        &self.target
    }

    fn load(&self) -> Result<Container, ToolCallFailure> {
        let bytes = std::fs::read(&self.target).map_err(|error| ToolCallFailure {
            code: "course_load_failed".into(),
            message: format!("cannot read {}: {error}", self.target.display()),
            details: None,
        })?;
        Container::load(&bytes).map_err(|error| ToolCallFailure {
            code: "course_load_failed".into(),
            message: format!("cannot load {}: {error}", self.target.display()),
            details: None,
        })
    }

    /// Persist a container atomically: write to a sibling temp file, then
    /// rename over the target. A failure anywhere before the rename leaves
    /// the original bytes untouched.
    fn save_atomically(&self, container: &Container) -> Result<(), ToolCallFailure> {
        let bytes = container.save().map_err(|error| ToolCallFailure {
            code: "course_save_failed".into(),
            message: format!("cannot serialize {}: {error}", self.target.display()),
            details: None,
        })?;
        write_atomically(&self.target, &bytes).map_err(|error| ToolCallFailure {
            code: "course_save_failed".into(),
            message: format!("cannot save {}: {error}", self.target.display()),
            details: None,
        })
    }
}

impl CourseToolHandler for FileHost {
    fn course_create(&mut self, stage: Stage) -> Result<CourseCreateOutcome, ToolCallFailure> {
        if self.target.exists() {
            return Err(ToolCallFailure {
                code: "target_exists".into(),
                message: format!(
                    "target {} already exists; course_create refuses to replace it",
                    self.target.display()
                ),
                details: None,
            });
        }
        let command = CourseTools::new()
            .course_create(stage)
            .map_err(tool_failure)?;
        let container = command.apply().map_err(tool_failure)?;
        let revision = container.manifest().revision;
        self.save_atomically(&container)?;
        Ok(CourseCreateOutcome { revision })
    }

    fn course_get(
        &mut self,
        request: CourseGetRequest,
    ) -> Result<CourseGetResult, ToolCallFailure> {
        let container = self.load()?;
        CourseTools::new()
            .course_get(&container, request)
            .map_err(tool_failure)
    }

    fn course_apply(
        &mut self,
        operations: Vec<CourseOperation>,
    ) -> Result<CourseApplyOutcome, ToolCallFailure> {
        let affected_scene_ids = operations
            .iter()
            .map(|operation| match operation {
                CourseOperation::AddScene { scene } => scene.id.clone(),
                CourseOperation::ReplaceScene { scene_id, .. } => scene_id.clone(),
            })
            .collect();
        let container = self.load()?;
        // The whole batch validates against the snapshot before anything is
        // written; a single issue leaves the target bytes untouched.
        let command = CourseTools::new()
            .course_apply(&container, operations)
            .map_err(tool_failure)?;
        let updated = command.apply().map_err(tool_failure)?;
        let revision = updated.manifest().revision;
        self.save_atomically(&updated)?;
        Ok(CourseApplyOutcome {
            revision,
            affected_scene_ids,
        })
    }

    fn course_validate(&mut self) -> Result<CourseValidation, ToolCallFailure> {
        let container = self.load()?;
        CourseTools::new()
            .course_validate(&container)
            .map_err(tool_failure)
    }
}

/// Write `bytes` to `target` atomically (sibling temp file + rename).
fn write_atomically(target: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let parent = target.parent().unwrap_or_else(|| Path::new("."));
    let stem = target
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("opencourse");
    let temp = parent.join(format!(".{stem}.mcp-tmp"));
    let write = std::fs::write(&temp, bytes).and_then(|()| std::fs::rename(&temp, target));
    if write.is_err() {
        // Best-effort cleanup so a failed save leaves no temp residue.
        let _ = std::fs::remove_file(&temp);
    }
    write
}

/// Map an M1 tool error onto the in-band structured failure.
fn tool_failure(error: CourseToolError) -> ToolCallFailure {
    match error {
        CourseToolError::InvalidStage { issues } => ToolCallFailure {
            code: "invalid_stage".into(),
            message: "stage failed validation".into(),
            details: Some(serde_json::to_value(issues).unwrap_or_default()),
        },
        CourseToolError::InvalidOperations { issues } => ToolCallFailure {
            code: "invalid_operations".into(),
            message: "course operation batch failed validation".into(),
            details: Some(serde_json::to_value(issues).unwrap_or_default()),
        },
        CourseToolError::NotWritable => ToolCallFailure {
            code: "not_writable".into(),
            message: "container is not writable by this format version".into(),
            details: None,
        },
        CourseToolError::Format(error) => ToolCallFailure {
            code: "course_container_failed".into(),
            message: error.to_string(),
            details: None,
        },
    }
}

#[cfg(test)]
mod mcp_course_tool_tests;
