//! Typed errors for the `.cr` container format.
//!
//! Every failure domain uses a typed error enum (`thiserror`). Error messages
//! are part of the agent-facing API. Error messages must never include
//! arbitrary entry contents (invariant: format errors are safe to surface).

use thiserror::Error;

/// Errors raised by `.cr` container operations.
#[derive(Debug, Error)]
pub enum FormatError {
    /// The input is not a valid ZIP archive.
    #[error("oc-format: invalid ZIP archive: {0}")]
    InvalidZip(String),

    /// `manifest.json` is missing from the archive.
    #[error("oc-format: missing manifest.json")]
    MissingManifest,

    /// `manifest.json` appears more than once in the archive.
    #[error("oc-format: duplicate manifest.json entry")]
    DuplicateManifest,

    /// `stage.json` is missing from the archive.
    #[error("oc-format: missing stage.json")]
    MissingStage,

    /// `stage.json` appears more than once in the archive.
    #[error("oc-format: duplicate stage.json entry")]
    DuplicateStage,

    /// A JSON document is malformed.
    #[error("oc-format: invalid JSON in {entry}: {message}")]
    InvalidJson {
        /// ZIP entry name that held the malformed JSON.
        entry: String,
        /// JSON parse error message.
        message: String,
    },

    /// The container format version is newer than what this build understands.
    #[error("oc-format: formatVersion {found} is newer than supported {supported}; save refused")]
    NewerFormatVersion {
        /// Version found in the manifest.
        found: String,
        /// Highest version this build can write.
        supported: String,
    },

    /// The manifest format version is not a well-formed `x.y.z` stamp.
    /// Refused rather than guessed as a writable legacy version - treating
    /// a strange stamp as old is how a future document silently downgrades.
    #[error("oc-format: malformed formatVersion {found:?} (expected \"x.y.z\"); save refused")]
    MalformedFormatVersion {
        /// The offending stamp (or a rendering of its absence).
        found: String,
    },

    /// A `runtime/*.jsonl` entry no longer starts with the exact bytes it
    /// carried at load (or first-append) time - the append-only
    /// learning-record contract was violated.
    #[error("oc-format: runtime entry {name} was modified beyond append; save refused")]
    AppendOnlyViolation {
        /// The offending runtime entry name.
        name: String,
    },

    /// The entry name is managed by a dedicated API and cannot be written
    /// through the generic byte-level setter.
    #[error("oc-format: entry name {name} is reserved; use the dedicated API for it")]
    ReservedEntryName {
        /// The reserved entry name.
        name: String,
    },

    /// A runtime source name cannot be turned into a safe `runtime/`
    /// entry name.
    #[error(
        "oc-format: invalid runtime source {stream:?} (allowed: letters, digits, '-', '_'; max 128 chars)"
    )]
    InvalidRuntimeSource {
        /// The rejected source name.
        stream: String,
    },

    /// A ZIP entry name is unsafe (absolute path or contains `..`).
    #[error("oc-format: unsafe ZIP entry name: {0}")]
    UnsafeEntryName(String),

    /// A `scenes/*.json` entry appears more than once in the archive.
    #[error("oc-format: duplicate scene entry: {0}")]
    DuplicateSceneEntry(String),

    /// A scene id cannot be turned into a safe `scenes/` entry name.
    #[error(
        "oc-format: invalid scene id {id:?} (allowed: letters, digits, '-', '_'; max 128 chars)"
    )]
    InvalidSceneId {
        /// The rejected scene id.
        id: String,
    },

    /// An entry exceeds the configured size limit.
    #[error("oc-format: ZIP entry '{name}' exceeds size limit ({size} > {limit})")]
    EntryTooLarge {
        /// Entry name (metadata only; never entry contents).
        name: String,
        /// Actual size.
        size: u64,
        /// Configured limit.
        limit: u64,
    },

    /// The archive exceeds the configured entry count limit.
    #[error("oc-format: ZIP archive has {count} entries (limit {limit})")]
    TooManyEntries {
        /// Actual entry count.
        count: usize,
        /// Configured limit.
        limit: usize,
    },

    /// The total uncompressed size exceeds the configured limit.
    #[error("oc-format: ZIP total uncompressed size {total} exceeds limit {limit}")]
    TotalSizeExceeded {
        /// Actual total size.
        total: u64,
        /// Configured limit.
        limit: u64,
    },

    /// An I/O error occurred while reading or writing.
    #[error("oc-format: I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// A ZIP crate error occurred.
    #[error("oc-format: ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),

    /// Serde JSON serialization failed.
    #[error("oc-format: JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Alias for `Result<T, FormatError>`.
pub type FormatResult<T> = Result<T, FormatError>;
