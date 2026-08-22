//! M0 integration acceptance — prove the full classroom compatibility chain.
//!
//! Scenario (M0-07 task card):
//! 1. Deserialize a real OpenMAIC fixture Stage, run structural validation.
//! 2. Package the Stage + Scenes into a `.cr` with unknown fields, an
//!    unknown ordinary entry, and an asset byte entry: stage metadata in
//!    `stage.json`, one `scenes/*.json` document per scene.
//! 3. Load, read back the full course, save, and reload.
//! 4. Assert: DSL semantics unchanged, unknown JSON fields preserved,
//!    untouched entries byte-identical, scenes and actions survive the
//!    round trip, course validation passes, newer format version refused
//!    for save.
//! 5. Migrate an old DSL-version document explicitly and inspect the
//!    `CompatibilityReport`.

use oc_dsl::{migrate_stage_json, validate_scene, Scene, Stage};
use oc_format::container::Container;
use oc_format::manifest::{FORMAT_VERSION, MANIFEST_ENTRY, STAGE_ENTRY};
use oc_format::runtime::{RuntimeRecord, SessionPhase, VisitTransition};
use serde_json::{json, Value};
use std::io::{Cursor, Write};

const STAGE_FIXTURE: &str = include_str!("../../oc-dsl/tests/fixtures/dsl/stage.json");
const SLIDE_FIXTURE: &str = include_str!("../../oc-dsl/tests/fixtures/dsl/scene-slide.json");
const QUIZ_FIXTURE: &str = include_str!("../../oc-dsl/tests/fixtures/dsl/scene-quiz.json");

fn build_cr_with_unknowns(stage: &Value) -> Vec<u8> {
    // Manifest with unknown field + stage with unknown fields + extra entries.
    let manifest = json!({
        "formatVersion": FORMAT_VERSION,
        "dslVersion": "0.1.0",
        "title": "Integration Course",
        "revision": 3,
        "changes": [],
        "unknownManifestField": { "nested": true }
    });

    let mut stage_with_unknowns = stage.clone();
    stage_with_unknowns
        .as_object_mut()
        .unwrap()
        .insert("futureStageField".to_string(), json!({"keep": [1, 2, 3]}));

    let asset_bytes: &[u8] = b"\x89PNG\r\n\x1a\nfake-asset-bytes";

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
        .write_all(&serde_json::to_vec(&stage_with_unknowns).unwrap())
        .unwrap();
    writer.start_file("unknown-entry.txt", options).unwrap();
    writer.write_all(b"unknown-entry-content").unwrap();
    writer.start_file("assets/logo.png", options).unwrap();
    writer.write_all(asset_bytes).unwrap();
    writer.finish().unwrap();
    cursor.into_inner()
}

#[test]
fn full_m0_round_trip_chain() {
    // ── 1. Real fixture → Stage + validation ──────────────────────────────
    let stage: Stage = serde_json::from_str(STAGE_FIXTURE).expect("stage fixture");
    let scene: Scene = serde_json::from_str(SLIDE_FIXTURE).expect("slide fixture");
    let quiz: Scene = serde_json::from_str(QUIZ_FIXTURE).expect("quiz fixture");
    let vr = validate_scene(&scene);
    assert!(vr.valid, "slide scene must validate: {:?}", vr.issues);
    let vr = validate_scene(&quiz);
    assert!(vr.valid, "quiz scene must validate: {:?}", vr.issues);

    // ── 2. Package into .cr with unknowns ─────────────────────────────────
    let stage_value = serde_json::to_value(&stage).unwrap();
    let bytes = build_cr_with_unknowns(&stage_value);
    let container = Container::load(&bytes).expect("load .cr");

    // Unknown manifest/stage fields preserved in raw DOM
    assert_eq!(
        container.manifest_raw()["unknownManifestField"]["nested"],
        true
    );
    assert_eq!(
        container.stage_raw()["futureStageField"]["keep"],
        json!([1, 2, 3])
    );

    // ── 3. Runtime records with two contentRevs, appended to the container
    // (the only runtime write path) ───────────────────────────────────────
    let mut container = container;
    container
        .append_runtime_record(
            "session",
            &RuntimeRecord::Session {
                runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
                id: "session-1".to_string(),
                time: 1_700_000_000_000,
                phase: SessionPhase::Start,
            },
        )
        .unwrap();
    for (id, rev, time) in [
        ("visit-1", 1, 1_700_000_000_001u64),
        ("visit-2", 2, 1_700_000_000_002),
    ] {
        container
            .append_runtime_record(
                "visit",
                &RuntimeRecord::SceneVisit {
                    runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
                    id: id.to_string(),
                    time: time as i64,
                    scene_id: "scene-slide-1".to_string(),
                    content_rev: rev,
                    transition: VisitTransition::Enter,
                    duration_ms: None,
                },
            )
            .unwrap();
    }

    // ── 4. Save / reload and assert ───────────────────────────────────────
    container.set_stage_json(&stage_value).unwrap();
    // Write the full course aggregate into the container: one
    // scenes/<id>.json document per scene.
    container.set_scene(&scene).unwrap();
    container.set_scene(&quiz).unwrap();
    let saved = container.save().expect("save");
    let reloaded = Container::load(&saved).expect("reload");

    // DSL data unchanged
    let reloaded_stage: Stage = serde_json::from_value(reloaded.stage_raw().clone()).unwrap();
    assert_eq!(reloaded_stage.id, stage.id);
    assert_eq!(reloaded_stage.name, stage.name);

    // The full course comes back: stage + scenes ordered by display order,
    // structurally valid, with actions and content revisions intact.
    let course = reloaded.course().expect("course");
    assert_eq!(course.stage.id, stage.id);
    let scene_ids: Vec<&str> = course
        .ordered_scenes()
        .iter()
        .map(|s| s.id.as_str())
        .collect();
    assert_eq!(scene_ids, ["scene-slide-1", "scene-quiz-1"]);
    let vr = course.validate();
    assert!(vr.valid, "reloaded course must validate: {:?}", vr.issues);
    let reloaded_slide = course.scene("scene-slide-1").unwrap();
    assert_eq!(reloaded_slide.content_rev, Some(2));
    assert_eq!(reloaded_slide.actions.as_ref().unwrap().len(), 2);
    let reloaded_quiz = course.scene("scene-quiz-1").unwrap();
    match &reloaded_quiz.content {
        oc_dsl::SceneContent::Quiz(quiz) => assert_eq!(quiz.questions.len(), 3),
        other => panic!("expected quiz content, got {other:?}"),
    }

    // Unknown fields preserved
    assert_eq!(
        reloaded.manifest_raw()["unknownManifestField"]["nested"],
        true
    );
    assert_eq!(
        reloaded.stage_raw()["futureStageField"]["keep"],
        json!([1, 2, 3])
    );

    // Asset and unknown entries byte-identical
    assert_eq!(
        reloaded.entry_bytes("assets/logo.png"),
        Some(b"\x89PNG\r\n\x1a\nfake-asset-bytes".as_slice())
    );
    assert_eq!(
        reloaded.entry_bytes("unknown-entry.txt"),
        Some(b"unknown-entry-content".as_slice())
    );

    // Runtime streams persisted inside the .cr: two sources, records in
    // order, mixed contentRevs readable.
    let mut sources = reloaded.runtime_sources();
    sources.sort();
    assert_eq!(sources, ["session", "visit"]);
    let session_records: Vec<_> = reloaded
        .runtime_log("session")
        .unwrap()
        .iter_records()
        .collect();
    assert_eq!(session_records.len(), 1);
    assert!(matches!(
        &session_records[0],
        Ok(RuntimeRecord::Session { id, .. }) if id == "session-1"
    ));
    let visit_bytes_round1 = reloaded
        .entry_bytes("runtime/visit.jsonl")
        .unwrap()
        .to_vec();
    let records: Vec<_> = reloaded
        .runtime_log("visit")
        .unwrap()
        .iter_records()
        .collect();
    assert_eq!(records.len(), 2);
    assert!(matches!(
        &records[0],
        Ok(RuntimeRecord::SceneVisit { content_rev: 1, .. })
    ));
    assert!(matches!(
        &records[1],
        Ok(RuntimeRecord::SceneVisit { content_rev: 2, .. })
    ));

    // Append-only across save/load cycles: a second append round leaves the
    // first round's bytes as an exact prefix.
    let mut round2 = reloaded;
    round2
        .append_runtime_record(
            "visit",
            &RuntimeRecord::SceneVisit {
                runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
                id: "visit-3".to_string(),
                time: 1_700_000_000_003,
                scene_id: "scene-slide-1".to_string(),
                content_rev: 2,
                transition: VisitTransition::Enter,
                duration_ms: None,
            },
        )
        .unwrap();
    let saved2 = round2.save().expect("save round 2");
    let round3 = Container::load(&saved2).expect("reload round 2");
    let visit_bytes_round3 = round3.entry_bytes("runtime/visit.jsonl").unwrap();
    assert!(visit_bytes_round3.starts_with(&visit_bytes_round1));
    assert_eq!(
        round3.runtime_log("visit").unwrap().iter_records().count(),
        3
    );

    // ── 5. Newer format version refused for save ──────────────────────────
    let future = json!({
        "formatVersion": "9.9.9",
        "dslVersion": "0.1.0",
        "title": "Future",
        "revision": 1
    });
    let future_container = build_future_container(&future);
    assert!(!future_container.is_writable());
    assert!(future_container.save().is_err());
}

fn build_future_container(manifest: &Value) -> Container {
    let mut cursor = Cursor::new(Vec::new());
    let mut writer = zip::ZipWriter::new(&mut cursor);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    writer.start_file(MANIFEST_ENTRY, options).unwrap();
    writer
        .write_all(&serde_json::to_vec(manifest).unwrap())
        .unwrap();
    writer.start_file(STAGE_ENTRY, options).unwrap();
    writer
        .write_all(
            serde_json::to_vec(&json!({"id":"s","name":"T","createdAt":1,"updatedAt":1}))
                .unwrap()
                .as_slice(),
        )
        .unwrap();
    writer.finish().unwrap();
    let bytes = cursor.into_inner();
    Container::load(&bytes).unwrap()
}

#[test]
fn explicit_migration_produces_compatibility_report() {
    // Unversioned stage JSON → migrated to current version with report.
    let stage: Stage = serde_json::from_str(STAGE_FIXTURE).expect("stage fixture");
    let value = serde_json::to_value(&stage).unwrap();
    let (migrated, report) = migrate_stage_json(&value).expect("migrate");
    assert_eq!(report.from_version, "0.0.0");
    assert_eq!(report.to_version, oc_dsl::DSL_VERSION);
    assert!(!report.entries.is_empty());
    assert_eq!(migrated["dslVersion"], oc_dsl::DSL_VERSION);
    // Caller decides when to save — no implicit on-disk write happened here.
}

#[test]
fn integration_chain_covers_mvp_actions() {
    // Slide fixture actions survive validation + serialization round-trip.
    let scene: Scene = serde_json::from_str(SLIDE_FIXTURE).expect("slide fixture");
    let vr = validate_scene(&scene);
    assert!(vr.valid);
    let actions = scene.actions.expect("actions");
    assert_eq!(actions.len(), 2);
    // Both action types are part of the MVP contract.
    assert_eq!(
        oc_dsl::ACTION_TYPES.len(),
        21,
        "all contract action types are declared"
    );
}
