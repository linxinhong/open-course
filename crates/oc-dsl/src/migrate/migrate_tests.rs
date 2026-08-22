//! Unit tests for the migrate module.

use super::*;
use crate::version::DSL_VERSION;

fn stage_json() -> Value {
    serde_json::json!({
        "id": "s1",
        "name": "Test",
        "createdAt": 1,
        "updatedAt": 1
    })
}

fn scene_json() -> Value {
    serde_json::json!({
        "id": "sc1",
        "stageId": "s1",
        "title": "Slide 1",
        "order": 1,
        "contentRev": 1,
        "type": "slide",
        "content": {
            "type": "slide",
            "canvas": {
                "id": "c1",
                "viewportSize": 1280,
                "viewportRatio": 1.6,
                "theme": {
                    "backgroundColor": "#fff",
                    "themeColors": [],
                    "fontColor": "#333",
                    "fontName": "Arial"
                },
                "elements": []
            }
        }
    })
}

#[test]
fn migrate_stage_stamps_version() {
    let value = stage_json();
    let (migrated, report) = migrate_stage_json(&value).expect("should succeed");
    // The original is unversioned, so migration stamps it.
    assert_eq!(migrated["dslVersion"], DSL_VERSION);
    assert_eq!(migrated["id"], "s1");
    assert_eq!(migrated["name"], "Test");
    assert_eq!(report.entries.len(), 1);
    assert_eq!(report.entries[0].code, "migrate.doc_version");
    assert_eq!(report.from_version, "0.0.0");
    assert_eq!(report.to_version, DSL_VERSION);
}

#[test]
fn migrate_scene_stamps_version() {
    let value = scene_json();
    let (migrated, report) = migrate_scene_json(&value).expect("should succeed");
    assert_eq!(migrated["dslVersion"], DSL_VERSION);
    assert_eq!(report.entries.len(), 1);
}

#[test]
fn migrate_is_idempotent() {
    let value = stage_json();
    let (m1, _) = migrate_stage_json(&value).expect("first pass");
    let (m2, r2) = migrate_stage_json(&m1).expect("second pass");
    assert_eq!(m1, m2);
    // Second pass: already at current version, no new entries.
    assert!(r2.entries.is_empty());
}

#[test]
fn unversioned_doc_needs_migration() {
    let value = stage_json();
    assert!(doc_needs_migration(&value).unwrap());
}

#[test]
fn current_version_doc_does_not_need_migration() {
    let mut value = stage_json();
    value.as_object_mut().unwrap().insert(
        "dslVersion".to_string(),
        Value::String(DSL_VERSION.to_string()),
    );
    assert!(!doc_needs_migration(&value).unwrap());
}

#[test]
fn newer_version_is_rejected() {
    let mut value = stage_json();
    value
        .as_object_mut()
        .unwrap()
        .insert("dslVersion".to_string(), Value::String("9.9.9".to_string()));
    let result = migrate_stage_json(&value);
    assert!(matches!(
        result,
        Err(MigrationError::DowngradeRefused { .. })
    ));
}

#[test]
fn malformed_stamp_is_rejected_not_guessed_as_legacy() {
    // A present-but-malformed stamp must surface as an error, never be
    // silently treated as the unversioned legacy epoch (which would make
    // the document look migratable/writable).
    let mut value = stage_json();
    value
        .as_object_mut()
        .unwrap()
        .insert("dslVersion".to_string(), Value::String("two".to_string()));
    let result = migrate_stage_json(&value);
    assert!(matches!(
        result,
        Err(MigrationError::Version(
            crate::error::VersionError::MalformedStamp { .. }
        ))
    ));
}

#[test]
fn migrate_does_not_mutate_input() {
    let value = stage_json();
    let original = value.clone();
    let _ = migrate_stage_json(&value);
    assert_eq!(value, original);
}

#[test]
fn non_object_is_not_migrated() {
    let value = Value::Null;
    let (migrated, report) = migrate_stage_json(&value).expect("should succeed");
    assert_eq!(migrated, Value::Null);
    assert!(report.entries.is_empty());
}
