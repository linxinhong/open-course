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

/// Directory prefix holding the append-only runtime learning records
/// (`runtime/<source>.jsonl`).
pub const RUNTIME_DIR: &str = "runtime/";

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
    /// Returns `false` when the manifest is stamped with a version newer
    /// than [`WRITABLE_FORMAT_VERSION`] or when the stamp is malformed.
    pub fn is_writable(&self) -> bool {
        compare_version_strings(&self.format_version, WRITABLE_FORMAT_VERSION)
            != std::cmp::Ordering::Greater
    }
}

/// Parse a well-formed `x.y.z` version into numeric parts.
///
/// Overflowing parts fail the parse (a stamp like
/// `99999999999999999999.0.0` is malformed for the container gate); the DSL
/// envelope keeps its own saturating rule for document stamps.
pub fn parse_format_version(s: &str) -> Option<(u64, u64, u64)> {
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let x = parts[0].parse().ok()?;
    let y = parts[1].parse().ok()?;
    let z = parts[2].parse().ok()?;
    Some((x, y, z))
}

/// Compare two `x.y.z` version strings numerically.
///
/// Returns `std::cmp::Ordering`. Malformed strings sort as *newer* than any
/// well-formed one: the consumer is the version gate, and refusing to write
/// a strange stamp is always safer than treating it as writable legacy -
/// which is exactly how a future document would silently downgrade.
pub fn compare_version_strings(a: &str, b: &str) -> std::cmp::Ordering {
    match (parse_format_version(a), parse_format_version(b)) {
        (Some(va), Some(vb)) => va.cmp(&vb),
        (None, None) => std::cmp::Ordering::Equal,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (Some(_), None) => std::cmp::Ordering::Less,
    }
}

/// Re-parse `formatVersion` from a raw manifest DOM and apply the write
/// gate: malformed stamps are refused (never guessed as legacy) and newer
/// stamps are refused (never silently downgraded).
///
/// This runs against the raw JSON - not the typed mirror - at every write
/// path, so no code path can stamp a future or corrupt version and save.
pub fn check_writable_version(manifest_raw: &serde_json::Value) -> crate::error::FormatResult<()> {
    use serde_json::Value;

    let found = match manifest_raw.get("formatVersion") {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => "absent".to_string(),
    };
    if parse_format_version(&found).is_none() {
        return Err(crate::error::FormatError::MalformedFormatVersion { found });
    }
    if compare_version_strings(&found, WRITABLE_FORMAT_VERSION) == std::cmp::Ordering::Greater {
        return Err(crate::error::FormatError::NewerFormatVersion {
            found,
            supported: WRITABLE_FORMAT_VERSION.to_string(),
        });
    }
    Ok(())
}

#[cfg(test)]
mod manifest_tests;
