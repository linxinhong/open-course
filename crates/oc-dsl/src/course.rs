//! In-memory course aggregate: one [`Stage`] plus its [`Scene`] collection.
//!
//! The aggregate is the unit the upper layers (prepare/teach/tutor) operate
//! on. Persistence maps the stage to `stage.json` and each scene to its own
//! `scenes/<id>.json` entry inside a `.cr` container: the upstream
//! `stage.schema.json` `Stage` is `additionalProperties: false`, so scenes
//! cannot live inside the stage document itself and stay wire-compatible at
//! the same time.

use crate::error::ValidationResult;
use crate::stage::{Scene, Stage};
use crate::validate::validate_course;

/// A whole course: the stage skeleton and every scene belonging to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Course {
    /// The stage (course skeleton metadata).
    pub stage: Stage,
    /// All scenes of the course, in stored (archive) order.
    pub scenes: Vec<Scene>,
}

impl Course {
    /// Assemble a course from a stage and its scenes.
    pub fn new(stage: Stage, scenes: Vec<Scene>) -> Self {
        Self { stage, scenes }
    }

    /// Scenes ordered by their display `order` (stable for equal orders).
    pub fn ordered_scenes(&self) -> Vec<&Scene> {
        let mut scenes: Vec<&Scene> = self.scenes.iter().collect();
        scenes.sort_by_key(|s| s.order);
        scenes
    }

    /// Look up a scene by id.
    pub fn scene(&self, id: &str) -> Option<&Scene> {
        self.scenes.iter().find(|s| s.id == id)
    }

    /// Course-level structural validation (stage + all scenes).
    pub fn validate(&self) -> ValidationResult {
        validate_course(&self.stage, &self.scenes)
    }
}

#[cfg(test)]
mod course_tests;
