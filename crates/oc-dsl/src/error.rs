//! Typed errors for the DSL contract.
//!
//! Every failure domain in this workspace gets its own typed error enum
//! (`thiserror`); `Result<_, String>` is forbidden (workspace `AGENTS.md`
//! invariant 5). Error messages are part of the agent-facing API, so wording
//! here is deliberate.

use thiserror::Error;

/// Errors raised by the version envelope / migration machinery
/// ([`crate::version`]).
///
/// Mirrors the fail-loud envelope rules of `@openmaic/dsl`'s `version.ts`:
/// a present-but-malformed stamp, an ambiguous cross-line envelope, and an
/// unstamped object on the no-epoch runtime line are all corrupt data that
/// must surface as an error rather than being silently guessed at.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VersionError {
    /// A version stamp is present but is not a well-formed `x.y.z` string.
    #[error("oc-dsl: invalid {key} stamp {raw:?} (expected \"x.y.z\")")]
    MalformedStamp {
        /// Envelope field that carried the malformed value.
        key: &'static str,
        /// The offending value.
        raw: String,
    },

    /// An object carries the sibling version line's stamp but not its own —
    /// an ambiguous envelope that is either a misrouted aggregate or a stray
    /// foreign stamp; neither silent answer is safe.
    #[error(
        "oc-dsl: object carries \"{other_key}\" but no \"{key}\" — a misrouted \
         aggregate from the other version line, or a stray foreign stamp; route \
         it to the correct runner or repair the envelope before migrating"
    )]
    CrossLine {
        /// The version line's own envelope field that is absent.
        key: &'static str,
        /// The sibling line's envelope field that is present.
        other_key: &'static str,
    },

    /// A wholly-unstamped object reached the runtime version line, which has
    /// no unversioned epoch - sessions are stamped at write time, so an
    /// unstamped object here is misrouted or a producer bug.
    #[error(
        "oc-dsl: object carries no version stamp; the runtime line has no \
         unversioned epoch - runtime sessions are stamped with \
         \"runtimeDslVersion\" at write time, so an unstamped object here is a \
         misrouted legacy document or an unstamped producer write"
    )]
    NoRuntimeEpoch,

    /// The document is stamped newer than the migration target. Returning it
    /// untouched would let a caller persist a future-stamped document through
    /// a "migration" call, so every runner refuses instead.
    #[error(
        "oc-dsl: document is at version {found} (newer than target {target}); \
         refusing instead of downgrading"
    )]
    NewerThanTarget {
        /// Version found on the document.
        found: String,
        /// Version the runner was targeting.
        target: String,
    },

    /// The migration ladder has no contiguous step from the document's version
    /// up to the target.
    #[error("oc-dsl: no migration path from \"{from}\" to \"{to}\"")]
    NoMigrationPath {
        /// Version the walk could not advance from.
        from: String,
        /// Version the walk was targeting.
        to: String,
    },

    /// The ladder failed to reach its target after consuming every step —
    /// a cyclic or non-advancing registry.
    #[error("oc-dsl: migration ladder did not reach \"{to}\" (stuck at \"{from}\")")]
    LadderStuck {
        /// Version the walk ended at.
        from: String,
        /// Version the walk was targeting.
        to: String,
    },
}

/// A single issue found during structural validation.
///
/// Each issue carries a stable machine-readable `code`, a JSON path to the
/// offending node, and a human-readable `message` suitable for agent display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    /// Stable machine-readable code (e.g. `"stage.missing_name"`).
    pub code: &'static str,
    /// JSON path to the offending node (e.g. `"/name"`).
    pub path: String,
    /// Human-readable description.
    pub message: String,
}

/// Result of a structural validation pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationResult {
    /// Whether the document passed all checks.
    pub valid: bool,
    /// All issues found (empty when valid).
    pub issues: Vec<ValidationIssue>,
}

impl ValidationResult {
    /// Create a passing result.
    pub fn ok() -> Self {
        Self {
            valid: true,
            issues: vec![],
        }
    }
}

/// A single operation recorded in a [`CompatibilityReport`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatEntry {
    /// Stable machine-readable operation code.
    pub code: &'static str,
    /// JSON path to the affected node.
    pub path: String,
    /// Human-readable description of what was done.
    pub description: String,
}

/// A report of all normalisation / migration operations applied to a document.
///
/// Every automatic modification is recorded: the original version, the target
/// version, and a list of entries describing each change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompatibilityReport {
    /// Version the document was at before the operation.
    pub from_version: String,
    /// Version the document is at after the operation.
    pub to_version: String,
    /// Every operation applied.
    pub entries: Vec<CompatEntry>,
}

impl CompatibilityReport {
    /// Create an empty report for a no-op pass.
    pub fn empty(from_version: &str, to_version: &str) -> Self {
        Self {
            from_version: from_version.to_string(),
            to_version: to_version.to_string(),
            entries: vec![],
        }
    }
}

/// Errors raised by the DSL migration operations ([`crate::migrate`]).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum MigrationError {
    /// The document is stamped with a version newer than the current DSL version;
    /// migration would be a downgrade, which is forbidden.
    #[error(
        "oc-dsl: document is at version {found} (newer than current {current}); downgrade refused"
    )]
    DowngradeRefused {
        /// The version found on the document.
        found: String,
        /// The current DSL version.
        current: String,
    },

    /// A version-related error from the envelope machinery.
    #[error(transparent)]
    Version(#[from] VersionError),
}
