//! `.cr` (classroom) single-file container: a ZIP archive holding
//! `manifest.json`, `stage.json`, `assets/`, `prompts/`, `runtime/*.jsonl`,
//! and an optional embedded `viewer.html`.
//!
//! Writes are raw-preserving: unknown fields survive a load/save round trip,
//! and a document stamped with a newer format version is rejected rather than
//! silently downgraded — see workspace `CLAUDE.md` invariants 3 and 4.
