//! Explicit DSL version migration with [`CompatibilityReport`].
//!
//! Every function is pure: it returns a new value and a report rather than
//! mutating the input. Migration only goes forward (older → current); a
//! document stamped with a newer version is rejected with a typed error.
//!
//! The migration ladder is defined in [`crate::version::DSL_MIGRATIONS`] and
//! walked by [`crate::version::migrate`]. This module provides the typed
//! document-level wrappers that integrate with the [`CompatibilityReport`].
//!
//! Migration operates on [`serde_json::Value`] (the raw JSON), not on typed
//! structs, because the `dslVersion` envelope field lives in the JSON layer
//! and is not part of the Rust struct definitions. The `oc-format` crate is
//! responsible for preserving unknown fields (including the version stamp)
//! across load/save cycles.

use serde_json::Value;

use crate::error::{CompatEntry, CompatibilityReport, MigrationError};
use crate::version::{self, dsl_version_of, DSL_VERSION};

/// Migrate a stage JSON document to the current DSL version.
///
/// Takes the raw JSON value of a stage, runs the version migration ladder,
/// and returns the migrated JSON with a [`CompatibilityReport`].
///
/// An unversioned document (no `dslVersion` field) is treated as legacy and
/// stamped to the current version.
///
/// # Errors
///
/// Returns [`MigrationError::DowngradeRefused`] if the document is stamped
/// with a version newer than [`DSL_VERSION`].
pub fn migrate_stage_json(value: &Value) -> Result<(Value, CompatibilityReport), MigrationError> {
    migrate_doc(value, "stage")
}

/// Migrate a scene JSON document to the current DSL version.
pub fn migrate_scene_json(value: &Value) -> Result<(Value, CompatibilityReport), MigrationError> {
    migrate_doc(value, "scene")
}

/// Shared migration logic for any document type.
fn migrate_doc(
    value: &Value,
    doc_kind: &str,
) -> Result<(Value, CompatibilityReport), MigrationError> {
    // Authoritative read: a malformed or cross-line stamp must surface, not
    // be guessed into the legacy epoch (which would make it "writable").
    let from_version = dsl_version_of(value)?;

    // Guard: never downgrade
    if version::compare_versions(&from_version, DSL_VERSION) == std::cmp::Ordering::Greater {
        return Err(MigrationError::DowngradeRefused {
            found: from_version,
            current: DSL_VERSION.to_string(),
        });
    }

    let migrated_value = version::migrate(value)?;
    let to_version = dsl_version_of(&migrated_value)?;

    let mut report = CompatibilityReport::empty(&from_version, &to_version);

    if from_version != to_version {
        report.entries.push(CompatEntry {
            code: "migrate.doc_version",
            path: "/".into(),
            description: format!(
                "Migrated {doc_kind} document from {from_version} to {to_version}"
            ),
        });
    }

    Ok((migrated_value, report))
}

/// Check whether a document JSON needs migration (is at an older version).
///
/// An unversioned document (no `dslVersion` field) is treated as legacy and
/// returns `true`.
pub fn doc_needs_migration(value: &Value) -> Result<bool, MigrationError> {
    Ok(version::needs_migration(value)?)
}

#[cfg(test)]
mod migrate_tests;
