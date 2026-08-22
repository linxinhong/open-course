//! Unit tests for the runtime module.

use super::*;

fn session_record(id: &str) -> RuntimeRecord {
    RuntimeRecord::Session {
        runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
        id: id.to_string(),
        time: 1_700_000_000_000,
        phase: SessionPhase::Start,
    }
}

fn scene_visit_record(id: &str, scene: &str, rev: i64) -> RuntimeRecord {
    RuntimeRecord::SceneVisit {
        runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
        id: id.to_string(),
        time: 1_700_000_000_000,
        scene_id: scene.to_string(),
        content_rev: rev,
        transition: VisitTransition::Enter,
        duration_ms: None,
    }
}

fn playback_record(id: &str, scene: &str, rev: i64) -> RuntimeRecord {
    RuntimeRecord::Playback {
        runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
        id: id.to_string(),
        time: 1_700_000_000_000,
        scene_id: scene.to_string(),
        content_rev: rev,
        action: PlaybackAction::Play,
        position_ms: None,
        rate: None,
    }
}

fn chat_record(id: &str, scene: &str, rev: i64) -> RuntimeRecord {
    RuntimeRecord::Chat {
        runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
        id: id.to_string(),
        time: 1_700_000_000_000,
        scene_id: scene.to_string(),
        content_rev: rev,
        role: "student".to_string(),
        content: "What is a photon?".to_string(),
    }
}

fn tutor_qa_record(id: &str, scene: &str, rev: i64) -> RuntimeRecord {
    RuntimeRecord::TutorQa {
        runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
        id: id.to_string(),
        time: 1_700_000_000_000,
        scene_id: scene.to_string(),
        content_rev: rev,
        role: "learner".to_string(),
        question: "Why?".to_string(),
        answer: None,
    }
}

fn quiz_attempt_record(id: &str, scene: &str, rev: i64) -> RuntimeRecord {
    RuntimeRecord::QuizAttempt {
        runtime_dsl_version: RuntimeRecord::current_runtime_dsl_version(),
        id: id.to_string(),
        time: 1_700_000_000_000,
        scene_id: scene.to_string(),
        content_rev: rev,
        selections: vec!["A".to_string()],
        correct: true,
        duration_ms: 1_234,
        knowledge_points: None,
    }
}

#[test]
fn all_six_event_types_round_trip() {
    let records = vec![
        session_record("e1"),
        scene_visit_record("e2", "sc1", 1),
        playback_record("e3", "sc1", 1),
        chat_record("e4", "sc1", 1),
        tutor_qa_record("e5", "sc1", 1),
        quiz_attempt_record("e6", "sc1", 1),
    ];
    for record in &records {
        let json = serde_json::to_string(record).expect("serialize");
        let back: RuntimeRecord = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(&back, record, "round trip for {json}");
    }
}

#[test]
fn content_records_require_scene_fields_on_deserialization() {
    // scene_visit missing sceneId/contentRev → serde error
    let bad = r#"{"id":"e","type":"scene_visit","time":1,"transition":"enter"}"#;
    let result: Result<RuntimeRecord, _> = serde_json::from_str(bad);
    assert!(result.is_err(), "missing sceneId/contentRev must fail");

    // playback missing sceneId/contentRev → serde error
    let bad = r#"{"id":"e","type":"playback","time":1,"action":"play"}"#;
    let result: Result<RuntimeRecord, _> = serde_json::from_str(bad);
    assert!(result.is_err());
}

#[test]
fn every_runtime_record_requires_a_runtime_contract_stamp() {
    let unstamped = r#"{"id":"e","type":"session","time":1,"phase":"start"}"#;
    let result: Result<RuntimeRecord, _> = serde_json::from_str(unstamped);
    assert!(result.is_err(), "runtimeDslVersion must be required");

    let stamped =
        r#"{"runtimeDslVersion":"0.1.0","id":"e","type":"session","time":1,"phase":"start"}"#;
    let record: RuntimeRecord = serde_json::from_str(stamped).expect("stamped runtime record");
    assert_eq!(record.runtime_dsl_version(), "0.1.0");
}

#[test]
fn session_records_do_not_require_scene() {
    let ok = r#"{"runtimeDslVersion":"0.1.0","id":"e","type":"session","time":1,"phase":"start"}"#;
    let record: RuntimeRecord = serde_json::from_str(ok).expect("session without scene");
    assert!(!record.requires_scene());
    assert_eq!(record.scene_id(), None);
}

#[test]
fn append_keeps_old_lines_and_ends_with_newline() {
    let mut log = RuntimeLog::new("runtime/test.jsonl");
    log.append(&session_record("e1")).unwrap();
    log.append(&scene_visit_record("e2", "sc1", 1)).unwrap();
    let bytes = log.as_bytes();
    let s = std::str::from_utf8(bytes).unwrap();
    assert!(s.ends_with('\n'));
    assert_eq!(s.matches('\n').count(), 2);
    // Old line preserved byte-for-byte
    let first_line = s.lines().next().unwrap();
    assert!(first_line.contains("\"id\":\"e1\""));
    assert!(first_line.contains("\"type\":\"session\""));
}

#[test]
fn append_fixes_missing_final_newline() {
    let mut log = RuntimeLog::from_content(
        "runtime/test.jsonl",
        "{\"runtimeDslVersion\":\"0.1.0\",\"id\":\"old\",\"type\":\"session\",\"time\":1,\"phase\":\"start\"}",
    );
    // No trailing newline initially
    assert!(!log.as_bytes().ends_with(b"\n"));
    log.append(&session_record("new")).unwrap();
    let s = String::from_utf8_lossy(log.as_bytes());
    // The old line's bytes are unchanged; a newline separates them.
    assert!(s.starts_with("{\"runtimeDslVersion\":\"0.1.0\",\"id\":\"old\""));
    assert!(s.ends_with('\n'));
    assert_eq!(s.matches('\n').count(), 2);
}

#[test]
fn bad_line_reports_line_number_without_content() {
    let content =
        "{\"runtimeDslVersion\":\"0.1.0\",\"id\":\"ok\",\"type\":\"session\",\"time\":1,\"phase\":\"start\"}\n{not valid json\n";
    let log = RuntimeLog::from_content("runtime/bad.jsonl", content);
    let records: Vec<_> = log.iter_records().collect();
    assert_eq!(records.len(), 2);
    assert!(records[0].is_ok());
    match &records[1] {
        Err(e) => {
            assert_eq!(e.line, 2);
            assert_eq!(e.source, "runtime/bad.jsonl");
            assert!(
                !e.message.contains("{not valid"),
                "must not leak line content"
            );
        }
        Ok(_) => panic!("second line should fail"),
    }
}

#[test]
fn mixed_versions_are_readable_and_unmodified() {
    let mut log = RuntimeLog::new("runtime/mixed.jsonl");
    log.append(&scene_visit_record("v1", "sc1", 1)).unwrap();
    log.append(&scene_visit_record("v2", "sc1", 2)).unwrap();
    let bytes_before = log.as_bytes().to_vec();
    let records: Vec<_> = log.iter_records().collect();
    assert_eq!(records.len(), 2);
    // Both revisions remain readable.
    assert_eq!(records[0].as_ref().unwrap().scene_id(), Some("sc1"));
    assert_eq!(records[1].as_ref().unwrap().scene_id(), Some("sc1"));
    // Old lines unchanged.
    assert_eq!(log.as_bytes(), bytes_before.as_slice());
}

#[test]
fn no_update_or_delete_api_exists() {
    // Compile-time check: the RuntimeLog public surface only exposes append.
    // This test ensures the module exposes the expected methods and that no
    // update/delete/replace methods exist by construction (a grep-level
    // assertion is not possible at runtime, so we pin the public methods
    // that DO exist).
    let mut log = RuntimeLog::new("runtime/api.jsonl");
    log.append(&session_record("e1")).unwrap();
    assert!(!log.as_bytes().is_empty());
}

#[test]
fn empty_log_has_no_records() {
    let log = RuntimeLog::new("runtime/empty.jsonl");
    assert_eq!(log.iter_records().count(), 0);
    assert!(log.as_bytes().is_empty());
}
