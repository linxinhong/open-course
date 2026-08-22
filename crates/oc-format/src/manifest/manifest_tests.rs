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
fn malformed_version_compares_as_newer_and_is_not_writable() {
    // Malformed stamps must sort as newer so the write gate refuses them;
    // treating them as legacy is how a future document silently downgrades.
    for bad in [
        "garbage",
        "0.1",
        "1.2.3.4",
        "v2.0.0",
        "99999999999999999999.0.0",
    ] {
        assert_eq!(
            compare_version_strings(bad, FORMAT_VERSION),
            std::cmp::Ordering::Greater,
            "malformed stamp {bad:?} must compare as newer"
        );
        assert_eq!(
            compare_version_strings(FORMAT_VERSION, bad),
            std::cmp::Ordering::Less
        );
        assert_eq!(compare_version_strings(bad, bad), std::cmp::Ordering::Equal);
        let mut m = Manifest::new("Test", "0.1.0");
        m.format_version = bad.to_string();
        assert!(
            !m.is_writable(),
            "malformed stamp {bad:?} must not be writable"
        );
    }
}

#[test]
fn writable_version_gate_rejects_malformed_raw_stamps() {
    use serde_json::json;
    for bad in ["garbage", "0.1", "99999999999999999999.0.0"] {
        let raw = json!({ "formatVersion": bad });
        assert!(matches!(
            check_writable_version(&raw),
            Err(crate::error::FormatError::MalformedFormatVersion { .. })
        ));
    }
    // Absent / non-string stamps are malformed too.
    assert!(matches!(
        check_writable_version(&json!({})),
        Err(crate::error::FormatError::MalformedFormatVersion { .. })
    ));
    assert!(matches!(
        check_writable_version(&json!({ "formatVersion": 7 })),
        Err(crate::error::FormatError::MalformedFormatVersion { .. })
    ));
    // Well-formed current and older stamps pass; newer is refused.
    assert!(check_writable_version(&json!({ "formatVersion": "0.1.0" })).is_ok());
    assert!(check_writable_version(&json!({ "formatVersion": "0.0.9" })).is_ok());
    assert!(matches!(
        check_writable_version(&json!({ "formatVersion": "9.9.9" })),
        Err(crate::error::FormatError::NewerFormatVersion { .. })
    ));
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
