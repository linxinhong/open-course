//! Tests for the `scenes/` course-aggregate support.

use std::io::{Cursor, Write};

use super::*;
use serde_json::json;

/// Build a minimal `.cr` with optional extra entries.
fn build_cr(extra: &[(&str, &[u8])]) -> Vec<u8> {
    let manifest = json!({
        "formatVersion": "0.1.0",
        "dslVersion": "0.1.0",
        "title": "T",
        "revision": 1
    });
    let stage = json!({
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

fn quiz_scene(id: &str, order: i64) -> Scene {
    serde_json::from_value(json!({
        "id": id,
        "stageId": "stage-1",
        "title": format!("Scene {id}"),
        "order": order,
        "type": "quiz",
        "content": {
            "type": "quiz",
            "questions": [
                { "id": "q1", "type": "single", "question": "Ready?" }
            ]
        }
    }))
    .unwrap()
}

#[test]
fn scenes_round_trip_through_container() {
    let bytes = build_cr(&[]);
    let mut container = Container::load(&bytes).expect("load");
    assert!(container.scenes().unwrap().is_empty());

    container.set_scene(&quiz_scene("quiz-b", 2)).unwrap();
    container.set_scene(&quiz_scene("quiz-a", 1)).unwrap();
    let saved = container.save().expect("save");
    let reloaded = Container::load(&saved).expect("reload");

    // Scenes come back ordered by display order.
    let scenes = reloaded.scenes().unwrap();
    let ids: Vec<&str> = scenes.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["quiz-a", "quiz-b"]);

    // The full course aggregate validates.
    let course = reloaded.course().unwrap();
    assert_eq!(course.stage.id, "stage-1");
    assert!(course.validate().valid);
    assert_eq!(course.ordered_scenes()[0].id, "quiz-a");
}

#[test]
fn scene_upsert_matches_by_id_and_preserves_unknown_fields() {
    // Hand-written scene file with a custom file name and an unknown field.
    let scene_json = serde_json::to_vec(&json!({
        "id": "intro",
        "stageId": "stage-1",
        "title": "Intro",
        "order": 1,
        "type": "quiz",
        "content": { "type": "quiz", "questions": [
            { "id": "q1", "type": "single", "question": "Ready?" }
        ]},
        "futureSceneField": { "keep": [1, 2, 3] }
    }))
    .unwrap();
    let bytes = build_cr(&[("scenes/intro-v1.json", &scene_json)]);
    let container = Container::load(&bytes).expect("load");

    // Unknown field visible in the raw DOM.
    assert_eq!(
        container.scene_raw("intro").unwrap()["futureSceneField"]["keep"],
        json!([1, 2, 3])
    );

    // Upsert by id keeps the original file name and patches known fields.
    let mut updated = container;
    let mut scene = updated.scenes().unwrap().remove(0);
    scene.title = "Intro (updated)".to_string();
    updated.set_scene(&scene).unwrap();
    let saved = updated.save().unwrap();
    let reloaded = Container::load(&saved).expect("reload");

    let raw = reloaded.scene_raw("intro").expect("scene survived");
    assert_eq!(raw["title"], "Intro (updated)");
    assert_eq!(raw["futureSceneField"]["keep"], json!([1, 2, 3]));

    // Exactly one scene entry exists (upsert, not append).
    let names: Vec<&str> = reloaded
        .entries
        .iter()
        .map(|e| e.name.as_str())
        .filter(|n| n.starts_with(SCENES_DIR))
        .collect();
    assert!(
        names.is_empty(),
        "scenes live in the scenes list, not entries"
    );
    assert_eq!(reloaded.scenes().unwrap().len(), 1);
}

#[test]
fn unsafe_scene_ids_are_rejected() {
    let bytes = build_cr(&[]);
    let mut container = Container::load(&bytes).expect("load");

    for bad_id in ["", "../evil", "a/b", "a\\b", "with space", ".hidden"] {
        let mut scene = quiz_scene("ok", 1);
        scene.id = bad_id.to_string();
        assert!(
            matches!(
                container.set_scene(&scene),
                Err(FormatError::InvalidSceneId { .. })
            ),
            "expected InvalidSceneId for {bad_id:?}"
        );
    }
    // Nothing was written for the rejected scenes.
    assert!(container.scenes().unwrap().is_empty());
}

#[test]
fn duplicate_scene_entry_is_error() {
    // ZIP with two entries named scenes/a.json, constructed with Python's
    // zipfile (the Rust `zip` writer refuses duplicates at write time).
    let bytes = base64_decode(
        "UEsDBBQAAAAIAGlCFl2CfrEuNAAAAE4AAAANAAAAbWFuaWZlc3QuanNvbqtWSssvyk0sCUstKs7Mz1OyUlAy0DPUM1DSUVBKKc7BJlySWZKTChIJAfGKUssyoUoMawFQSwMEFAAAAAgAaUIWXTrRKkQrAAAAOAAAAAoAAABzdGFnZS5qc29uq1bKTFGyUlAqVtJRUMpLzE0FcUJAnOSi1MSS1BTHEqCIIZBfWpCC4NcCAFBLAwQUAAAACABpQhZdxehgsR0AAAAdAAAADQAAAHNjZW5lcy9hLmpzb26rVspMUbJSUEpU0lFQSistKS1KdctMzQGJGdYCAFBLAwQUAAAACABpQhZdzSYe+g4AAAAMAAAADQAAAHNjZW5lcy9hLmpzb26rVspMUbJSUEo0UqoFAFBLAQIUAxQAAAAIAGlCFl2CfrEuNAAAAE4AAAANAAAAAAAAAAAAAACAAQAAAABtYW5pZmVzdC5qc29uUEsBAhQDFAAAAAgAaUIWXTrRKkQrAAAAOAAAAAoAAAAAAAAAAAAAAIABXwAAAHN0YWdlLmpzb25QSwECFAMUAAAACABpQhZdxehgsR0AAAAdAAAADQAAAAAAAAAAAAAAgAGyAAAAc2NlbmVzL2EuanNvblBLAQIUAxQAAAAIAGlCFl3NJh76DgAAAAwAAAANAAAAAAAAAAAAAACAAfoAAABzY2VuZXMvYS5qc29uUEsFBgAAAAAEAAQA6QAAADMBAAAAAA==",
    );
    let result = Container::load(&bytes);
    assert!(
        matches!(result, Err(FormatError::DuplicateSceneEntry(_))),
        "expected DuplicateSceneEntry, got: {result:?}"
    );
}

fn base64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0u32;
    for c in s.bytes() {
        let value = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => {
                break;
            }
            _ => continue,
        } as u32;
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }
    out
}
