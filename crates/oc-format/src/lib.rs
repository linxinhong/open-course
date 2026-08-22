//! `.cr` (classroom) single-file container: a ZIP archive holding
//! `manifest.json`, `stage.json`, `scenes/*.json`, `assets/`, `prompts/`,
//! `runtime/*.jsonl`, and an optional embedded `viewer.html`.
//!
//! Writes are raw-preserving: unknown fields survive a load/save round trip,
//! and a document stamped with a newer format version is rejected rather than
//! silently downgraded - see workspace `AGENTS.md` invariants 3 and 4.

pub mod container;
pub mod error;
pub mod manifest;
pub mod runtime;

pub use container::{
    load_from_reader, save_to_writer, Container, Limits, RawEntry, DEFAULT_MAX_ENTRIES,
    DEFAULT_MAX_ENTRY_SIZE, DEFAULT_MAX_TOTAL_SIZE,
};
pub use error::{FormatError, FormatResult};
pub use manifest::{
    compare_version_strings, Manifest, ManifestChange, FORMAT_VERSION, MANIFEST_ENTRY, SCENES_DIR,
    STAGE_ENTRY, WRITABLE_FORMAT_VERSION,
};
pub use runtime::{
    EventType, JsonLineError, PlaybackAction, RuntimeLog, RuntimeRecord, SessionPhase,
    VisitTransition,
};
