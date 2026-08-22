//! Tests for the runtime JSONL container integration and the save-time
//! invariant enforcement.
//!
//! The save-gate tests reach into the (private) fields on purpose: callers
//! outside the crate cannot bypass the public API, but the gate must still
//! catch an internal corruption before any byte is emitted.

use std::io::{Cursor, Write};

use super::*;
use crate::runtime::{RuntimeRecord, SessionPhase, VisitTransition};

/// Build a `.cr` with a manifest at `format_version` and optional extras.
fn build_cr_with_version(format_version: &str, extra: &[(&str, &[u8])]) -> Vec<u8> {
    let manifest = serde_json::json!({
        "formatVersion": format_version,
        "dslVersion": "0.1.0",
        "title": "T",
        "revision": 1
    });
    let stage = serde_json::json!({
        "id": "stage-1",
        "name": "Test",
        "createdAt": 1,
        "updatedAt": 1
    });

    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(&serde_json::to_vec(&manifest).unwrap())
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(&serde_json::to_vec(&stage).unwrap())
        .unwrap();
    for (name, bytes) in extra {
        writer.start_file(*name, options).unwrap();
        writer.write_all(bytes).unwrap();
    }
    writer.finish().unwrap();
    cursor.into_inner()
}

fn visit(id: &str, rev: i64) -> RuntimeRecord {
    RuntimeRecord::SceneVisit {
        runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
        id: id.to_string(),
        time: 1_700_000_000_000,
        scene_id: "scene-1".to_string(),
        content_rev: rev,
        transition: VisitTransition::Enter,
        duration_ms: None,
    }
}

const EXISTING_LOG: &[u8] = b"{\"runtimeDslVersion\":\"0.1.0\",\"id\":\"v0\",\"type\":\"scene_visit\",\"time\":1,\"sceneId\":\"scene-1\",\"contentRev\":1,\"transition\":\"enter\"}\n";

#[test]
fn runtime_append_round_trip_preserves_existing_bytes() {
    let bytes = build_cr_with_version("0.1.0", &[("runtime/visit.jsonl", EXISTING_LOG)]);
    let mut container = Container::load(&bytes).expect("load");

    // The existing stream reads back with its records.
    assert_eq!(container.runtime_sources(), ["visit"]);
    assert_eq!(
        container
            .runtime_log("visit")
            .unwrap()
            .iter_records()
            .count(),
        1
    );

    container
        .append_runtime_record("visit", &visit("v1", 1))
        .unwrap();
    container
        .append_runtime_record("visit", &visit("v2", 2))
        .unwrap();
    let saved = container.save().expect("save");
    let reloaded = Container::load(&saved).expect("reload");

    // Old bytes survive as an exact prefix; records iterate in order with
    // mixed contentRevs.
    let new_bytes = reloaded.entry_bytes("runtime/visit.jsonl").unwrap();
    assert!(new_bytes.starts_with(EXISTING_LOG));
    let records: Vec<_> = reloaded
        .runtime_log("visit")
        .unwrap()
        .iter_records()
        .collect();
    assert_eq!(records.len(), 3);
    assert!(matches!(&records[1], Ok(RuntimeRecord::SceneVisit { id, .. }) if id == "v1"));
    assert!(matches!(
        &records[2],
        Ok(RuntimeRecord::SceneVisit { content_rev: 2, .. })
    ));
}

#[test]
fn append_creates_new_stream_and_missing_source_reads_empty() {
    let bytes = build_cr_with_version("0.1.0", &[]);
    let container = Container::load(&bytes).expect("load");

    // Missing stream reads as an empty log.
    assert_eq!(
        container
            .runtime_log("session")
            .unwrap()
            .iter_records()
            .count(),
        0
    );

    let mut container = container;
    container
        .append_runtime_record(
            "session",
            &RuntimeRecord::Session {
                runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
                id: "session-1".to_string(),
                time: 1,
                phase: SessionPhase::Start,
            },
        )
        .unwrap();
    let saved = container.save().unwrap();
    let reloaded = Container::load(&saved).unwrap();
    assert_eq!(reloaded.runtime_sources(), ["session"]);
    assert_eq!(
        reloaded
            .runtime_log("session")
            .unwrap()
            .iter_records()
            .count(),
        1
    );
}

#[test]
fn invalid_runtime_sources_are_rejected() {
    let mut container = Container::load(&build_cr_with_version("0.1.0", &[])).unwrap();
    for bad in ["", "../evil", "a/b", "a\\b", "with space"] {
        assert!(matches!(
            container.runtime_log(bad),
            Err(FormatError::InvalidRuntimeSource { .. })
        ));
        assert!(matches!(
            container.append_runtime_record(bad, &visit("v", 1)),
            Err(FormatError::InvalidRuntimeSource { .. })
        ));
    }
    // Nothing was created for rejected sources.
    assert!(container.runtime_sources().is_empty());
}

#[test]
fn non_utf8_runtime_log_is_a_typed_error() {
    let bytes = build_cr_with_version("0.1.0", &[("runtime/bad.jsonl", b"\xff\xfe not utf8\n")]);
    let container = Container::load(&bytes).expect("load");
    assert!(matches!(
        container.runtime_log("bad"),
        Err(FormatError::InvalidJson { .. })
    ));
}

#[test]
fn malformed_format_version_rejects_save() {
    for bad in ["garbage", "0.1", "v2.0.0", "99999999999999999999.0.0"] {
        let bytes = build_cr_with_version(bad, &[]);
        let container = Container::load(&bytes)
            .unwrap_or_else(|e| panic!("load must allow read-only diagnosis ({bad}): {e:?}"));
        assert!(!container.is_writable(), "must not be writable ({bad})");
        assert!(
            matches!(
                container.save(),
                Err(FormatError::MalformedFormatVersion { .. })
            ),
            "save must refuse malformed stamp ({bad})"
        );
    }
}

#[test]
fn save_refuses_tampered_runtime_entry() {
    let bytes = build_cr_with_version("0.1.0", &[("runtime/visit.jsonl", EXISTING_LOG)]);
    let mut container = Container::load(&bytes).unwrap();
    // Corrupt the stream beyond append - only reachable inside the crate,
    // but the save gate must still catch it.
    for entry in &mut container.entries {
        if entry.name == "runtime/visit.jsonl" {
            entry.bytes = Some(b"{\"tampered\":true}\n".to_vec());
        }
    }
    assert!(matches!(
        container.save(),
        Err(FormatError::AppendOnlyViolation { .. })
    ));
}

#[test]
fn save_refuses_unsafe_entry_added_internally() {
    let mut container = Container::load(&build_cr_with_version("0.1.0", &[])).unwrap();
    container.entries.push(RawEntry {
        name: "../evil.txt".to_string(),
        bytes: Some(b"evil".to_vec()),
    });
    assert!(matches!(
        container.save(),
        Err(FormatError::UnsafeEntryName(_))
    ));
}

#[test]
fn save_refuses_internally_restamped_future_version() {
    // The typed mirror stays writable; only the raw DOM is patched to a
    // future stamp. The save gate re-parses the raw DOM, so it refuses.
    let mut container = Container::load(&build_cr_with_version("0.1.0", &[])).unwrap();
    container.manifest_raw["formatVersion"] = serde_json::json!("9.9.9");
    assert!(container.manifest().is_writable());
    assert!(matches!(
        container.save(),
        Err(FormatError::NewerFormatVersion { .. })
    ));
}

#[test]
fn set_entry_bytes_rejects_reserved_and_unsafe_names() {
    let mut container = Container::load(&build_cr_with_version("0.1.0", &[])).unwrap();
    for name in [
        "manifest.json",
        "stage.json",
        "scenes/a.json",
        "runtime/visit.jsonl",
    ] {
        assert!(
            matches!(
                container.set_entry_bytes(name, b"x".to_vec()),
                Err(FormatError::ReservedEntryName { .. })
            ),
            "expected ReservedEntryName for {name}"
        );
    }
    assert!(matches!(
        container.set_entry_bytes("../evil.txt", b"x".to_vec()),
        Err(FormatError::UnsafeEntryName(_))
    ));
}

#[test]
fn set_entry_bytes_upserts_and_round_trips() {
    let mut container = Container::load(&build_cr_with_version("0.1.0", &[])).unwrap();
    container
        .set_entry_bytes("assets/new.png", b"new".to_vec())
        .unwrap();
    container
        .set_entry_bytes("assets/new.png", b"replaced".to_vec())
        .unwrap();
    let saved = container.save().unwrap();
    let reloaded = Container::load(&saved).unwrap();
    assert_eq!(
        reloaded.entry_bytes("assets/new.png"),
        Some(b"replaced".as_slice())
    );
}
