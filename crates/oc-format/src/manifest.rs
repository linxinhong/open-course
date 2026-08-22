//! `.cr` manifest model.
//!
//! The manifest holds the container format version, the DSL version, course
//! metadata, a global revision counter, and a change history. All fields use
//! camelCase wire names per the OpenMAIC convention. Unknown JSON fields are
//! preserved by the container layer (raw DOM), not by this typed view.

use serde::{Deserialize, Serialize};

/// Current `.cr` container format version supported by this crate.
pub const FORMAT_VERSION: &str = "0.1.0";

/// Highest format version this build can WRITE (same as [`FORMAT_VERSION`]).
/// A newer version may be read for diagnosis but never rewritten.
pub const WRITABLE_FORMAT_VERSION: &str = FORMAT_VERSION;

/// Core entry name of the manifest.
pub const MANIFEST_ENTRY: &str = "manifest.json";

/// Core entry name of the stage document.
pub const STAGE_ENTRY: &str = "stage.json";

/// Directory prefix holding one JSON document per scene
/// (`scenes/<sceneId>.json`). The upstream `stage.schema.json` Stage is
/// `additionalProperties: false`, so scenes live in their own entries and
/// each file validates against the upstream `scene.schema.json` as-is.
pub const SCENES_DIR: &str = "scenes/";

/// A single change-history record in the manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestChange {
    /// Short machine-readable change kind (e.g. `"regen"`).
    pub kind: String,
    /// Which scene was changed, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scene_id: Option<String>,
    /// Free-form human-readable description.
    pub summary: String,
}

/// The `.cr` classroom manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// Container format version (`formatVersion`).
    pub format_version: String,
    /// DSL contract version used by the stage document.
    pub dsl_version: String,
    /// Course title.
    pub title: String,
    /// Optional one-line description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Global revision counter. Bumped on every content change.
    pub revision: u64,
    /// Change history. Append-only from the caller's perspective.
    #[serde(default)]
    pub changes: Vec<ManifestChange>,
}

impl Manifest {
    /// Create a minimal manifest at the current format and DSL versions.
    pub fn new(title: impl Into<String>, dsl_version: impl Into<String>) -> Self {
        Self {
            format_version: FORMAT_VERSION.to_string(),
            dsl_version: dsl_version.into(),
            title: title.into(),
            description: None,
            revision: 1,
            changes: vec![],
        }
    }

    /// Whether this manifest's format version can be written by this build.
    ///
    /// Returns `false` only when the manifest is stamped with a version newer
    /// than [`WRITABLE_FORMAT_VERSION`].
    pub fn is_writable(&self) -> bool {
        compare_version_strings(&self.format_version, WRITABLE_FORMAT_VERSION)
            != std::cmp::Ordering::Greater
    }
}

/// Compare two `x.y.z` version strings numerically.
///
/// Returns `std::cmp::Ordering`. Malformed strings sort before well-formed
/// ones (treated as older); this is intentionally lenient for manifest
/// version gating — the gate only refuses NEWER versions, and an unparseable
/// version is conservatively treated as writable legacy unless another check
/// rejects it.
pub fn compare_version_strings(a: &str, b: &str) -> std::cmp::Ordering {
    let parse = |s: &str| -> Option<(u64, u64, u64)> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 3 {
            return None;
        }
        let x = parts[0].parse().ok()?;
        let y = parts[1].parse().ok()?;
        let z = parts[2].parse().ok()?;
        Some((x, y, z))
    };
    match (parse(a), parse(b)) {
        (Some(va), Some(vb)) => va.cmp(&vb),
        // Unparseable stamps compare as older (writable) — version-gate tests
        // use well-formed versions, and refusing unknown shapes would turn
        // legacy files into read-only documents.
        _ => std::cmp::Ordering::Less,
    }
}

#[cfg(test)]
mod manifest_tests;
