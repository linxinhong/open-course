//! Deterministic, idempotent normalization for the DSL contract.
//!
//! Every function is pure: it returns a new value and a [`CompatibilityReport`]
//! rather than mutating the input. Running normalize twice produces the same
//! result and the same report as running it once (idempotent).
//!
//! Ported from `@openmaic/dsl` `src/normalize.ts` (v0.7.0, MIT).

use crate::error::{CompatEntry, CompatibilityReport};
use crate::stage::{Scene, Stage};
use crate::version::DSL_VERSION;

/// Normalize a [`Stage`] to the current DSL version.
///
/// Operations performed:
/// - Defaults `contentRev` to 0 on every scene that lacks it.
///
/// Idempotent: running this twice yields the same stage and report.
pub fn normalize_stage(
    stage: &Stage,
    scenes: &[Scene],
) -> (Stage, Vec<Scene>, CompatibilityReport) {
    let mut report = CompatibilityReport::empty(DSL_VERSION, DSL_VERSION);
    let norm_stage = stage.clone();
    let mut norm_scenes: Vec<Scene> = scenes.to_vec();

    for (i, scene) in norm_scenes.iter_mut().enumerate() {
        if scene.content_rev.is_none() {
            scene.content_rev = Some(0);
            report.entries.push(CompatEntry {
                code: "normalize.default_content_rev",
                path: format!("/scenes/{i}/contentRev"),
                description: format!("Defaulted missing contentRev to 0 for scene '{}'", scene.id),
            });
        }
    }

    // If any changes were made, note the from_version as pre-normalization.
    if !report.entries.is_empty() {
        report.from_version = "<unversioned>".to_string();
    }

    (norm_stage, norm_scenes, report)
}

/// Normalize a single [`Scene`].
pub fn normalize_scene(scene: &Scene) -> (Scene, CompatibilityReport) {
    let mut report = CompatibilityReport::empty(DSL_VERSION, DSL_VERSION);
    let mut norm = scene.clone();

    if norm.content_rev.is_none() {
        norm.content_rev = Some(0);
        report.entries.push(CompatEntry {
            code: "normalize.default_content_rev",
            path: "/contentRev".into(),
            description: format!("Defaulted missing contentRev to 0 for scene '{}'", norm.id),
        });
        report.from_version = "<unversioned>".to_string();
    }

    (norm, report)
}

#[cfg(test)]
mod normalize_tests;
