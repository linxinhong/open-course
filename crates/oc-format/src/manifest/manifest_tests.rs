//! Unit tests for the manifest module.

use super::*;

#[test]
fn minimal_manifest_round_trips() {
    let m = Manifest::new("Test Course", "0.1.0");
    let value = serde_json::to_value(&m).expect("serialize");
    assert_eq!(value["formatVersion"], FORMAT_VERSION);
    assert_eq!(value["dslVersion"], "0.1.0");
    assert_eq!(value["revision"], 1);
    let back: Manifest = serde_json::from_value(value).expect("deserialize");
    assert_eq!(back, m);
}

#[test]
fn current_version_is_writable() {
    let m = Manifest::new("Test", "0.1.0");
    assert!(m.is_writable());
}

#[test]
fn newer_version_is_not_writable() {
    let mut m = Manifest::new("Test", "0.1.0");
    m.format_version = "0.2.0".to_string();
    assert!(!m.is_writable());
}

#[test]
fn older_version_is_writable() {
    let mut m = Manifest::new("Test", "0.1.0");
    m.format_version = "0.0.1".to_string();
    assert!(m.is_writable());
}

#[test]
fn version_compare_orders() {
    assert_eq!(
        compare_version_strings("0.1.0", "0.1.0"),
        std::cmp::Ordering::Equal
    );
    assert_eq!(
        compare_version_strings("0.1.0", "0.2.0"),
        std::cmp::Ordering::Less
    );
    assert_eq!(
        compare_version_strings("9.9.9", "0.1.0"),
        std::cmp::Ordering::Greater
    );
}

#[test]
fn changes_serialize_with_camel_case() {
    let mut m = Manifest::new("Test", "0.1.0");
    m.changes.push(ManifestChange {
        kind: "regen".to_string(),
        scene_id: Some("sc1".to_string()),
        summary: "Regenerated scene".to_string(),
    });
    let value = serde_json::to_value(&m).expect("serialize");
    assert_eq!(value["changes"][0]["sceneId"], "sc1");
}
