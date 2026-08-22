//! Runtime learning-record model — append-only typed JSONL.
//!
//! Records are line-delimited JSON (`JSONL`) in `runtime/*.jsonl`. Every
//! content-related record carries `sceneId` + `contentRev` so it stays
//! interpretable after content updates (`docs/design.md` §4.4).
//!
//! ## Scene exception
//!
//! `session` events describe a whole learning session and have no natural
//! scene; they therefore carry neither `sceneId` nor `contentRev`. This is
//! the ONLY event kind without those fields — see [`RuntimeRecord::Session`].
//!
//! ## Time contract
//!
//! Timestamps are caller-injected (milliseconds since the Unix epoch). This
//! module never reads the system clock, so record streams are reproducible
//! and testable.
//!
//! ## Append-only contract
//!
//! The public write API only exposes [`RuntimeLog::append`]. There is no
//! update/delete/replace runtime record API. Container-level rewrites may
//! only append to the logical JSONL content; existing lines are preserved
//! byte-for-byte in order.

use std::fmt;

use oc_dsl::RUNTIME_DSL_VERSION;
use serde::{Deserialize, Serialize};

use crate::error::FormatResult;

/// Event types in the runtime stream (`docs/design.md` §4.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    Session,
    SceneVisit,
    Playback,
    Chat,
    TutorQa,
    QuizAttempt,
}

/// Session phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionPhase {
    Start,
    End,
}

/// Scene visit transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisitTransition {
    Enter,
    Leave,
}

/// Playback action kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackAction {
    Play,
    Pause,
    Seek,
    RateChange,
}

/// A single runtime record.
///
/// The wire envelope is:
/// ```json
/// { "id": "...", "type": "scene_visit", "time": 1234567890, "sceneId": "s1", "contentRev": 1, ... }
/// ```
///
/// `session` events have no scene (`sceneId` / `contentRev` absent).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuntimeRecord {
    /// A learning session start/end.
    Session {
        /// Runtime-record contract version. Every persisted runtime record
        /// is stamped; this line deliberately has no unversioned epoch.
        #[serde(rename = "runtimeDslVersion")]
        runtime_dsl_version: String,
        /// Stable event ID.
        id: String,
        /// Caller-injected epoch milliseconds.
        time: i64,
        /// Session phase.
        phase: SessionPhase,
    },
    /// Enter/leave a scene with dwell time.
    #[serde(rename_all = "camelCase")]
    SceneVisit {
        /// Runtime-record contract version.
        #[serde(rename = "runtimeDslVersion")]
        runtime_dsl_version: String,
        /// Stable event ID.
        id: String,
        /// Caller-injected epoch milliseconds.
        time: i64,
        /// Scene this event refers to.
        scene_id: String,
        /// Content revision this event was recorded against.
        content_rev: i64,
        /// Enter or leave.
        transition: VisitTransition,
        /// Dwell duration in milliseconds (on leave).
        #[serde(skip_serializing_if = "Option::is_none")]
        duration_ms: Option<u64>,
    },
    /// Playback controls.
    #[serde(rename_all = "camelCase")]
    Playback {
        /// Runtime-record contract version.
        #[serde(rename = "runtimeDslVersion")]
        runtime_dsl_version: String,
        /// Stable event ID.
        id: String,
        /// Caller-injected epoch milliseconds.
        time: i64,
        /// Scene this event refers to.
        scene_id: String,
        /// Content revision this event was recorded against.
        content_rev: i64,
        /// What playback operation happened.
        action: PlaybackAction,
        /// Playback position in milliseconds (for seek).
        #[serde(skip_serializing_if = "Option::is_none")]
        position_ms: Option<u64>,
        /// New playback rate (for rate change).
        #[serde(skip_serializing_if = "Option::is_none")]
        rate: Option<f64>,
    },
    /// Classroom chat message.
    #[serde(rename_all = "camelCase")]
    Chat {
        /// Runtime-record contract version.
        #[serde(rename = "runtimeDslVersion")]
        runtime_dsl_version: String,
        /// Stable event ID.
        id: String,
        /// Caller-injected epoch milliseconds.
        time: i64,
        /// Scene this event refers to.
        scene_id: String,
        /// Content revision this event was recorded against.
        content_rev: i64,
        /// Speaking role (teacher/assistant/student).
        role: String,
        /// Chat text.
        content: String,
    },
    /// Tutoring Q&A turn.
    #[serde(rename_all = "camelCase")]
    TutorQa {
        /// Runtime-record contract version.
        #[serde(rename = "runtimeDslVersion")]
        runtime_dsl_version: String,
        /// Stable event ID.
        id: String,
        /// Caller-injected epoch milliseconds.
        time: i64,
        /// Scene this event refers to.
        scene_id: String,
        /// Content revision this event was recorded against.
        content_rev: i64,
        /// Who asked (learner/agent).
        role: String,
        /// Question text or a safe content reference.
        question: String,
        /// Answer text or a safe content reference.
        #[serde(skip_serializing_if = "Option::is_none")]
        answer: Option<String>,
    },
    /// Quiz attempt result.
    #[serde(rename_all = "camelCase")]
    QuizAttempt {
        /// Runtime-record contract version.
        #[serde(rename = "runtimeDslVersion")]
        runtime_dsl_version: String,
        /// Stable event ID.
        id: String,
        /// Caller-injected epoch milliseconds.
        time: i64,
        /// Scene this event refers to.
        scene_id: String,
        /// Content revision this event was recorded against.
        content_rev: i64,
        /// Selected option values (e.g. `["A"]`, `["A","C"]`).
        selections: Vec<String>,
        /// Whether the attempt was graded correct.
        correct: bool,
        /// Time spent in milliseconds.
        duration_ms: u64,
        /// Knowledge point identifiers (optional).
        #[serde(skip_serializing_if = "Option::is_none")]
        knowledge_points: Option<Vec<String>>,
    },
}

impl RuntimeRecord {
    /// Current runtime-record contract stamp for newly constructed records.
    pub fn current_runtime_dsl_version() -> String {
        RUNTIME_DSL_VERSION.to_string()
    }

    /// The event type discriminant.
    pub fn event_type(&self) -> EventType {
        match self {
            Self::Session { .. } => EventType::Session,
            Self::SceneVisit { .. } => EventType::SceneVisit,
            Self::Playback { .. } => EventType::Playback,
            Self::Chat { .. } => EventType::Chat,
            Self::TutorQa { .. } => EventType::TutorQa,
            Self::QuizAttempt { .. } => EventType::QuizAttempt,
        }
    }

    /// Whether this record is content-related and therefore must carry
    /// `sceneId` + `contentRev`. Only [`RuntimeRecord::Session`] is exempt.
    pub fn requires_scene(&self) -> bool {
        !matches!(self, Self::Session { .. })
    }

    /// The record's `sceneId`, when present.
    pub fn scene_id(&self) -> Option<&str> {
        match self {
            Self::Session { .. } => None,
            Self::SceneVisit { scene_id, .. }
            | Self::Playback { scene_id, .. }
            | Self::Chat { scene_id, .. }
            | Self::TutorQa { scene_id, .. }
            | Self::QuizAttempt { scene_id, .. } => Some(scene_id),
        }
    }

    /// The serialized runtime-record contract version.
    pub fn runtime_dsl_version(&self) -> &str {
        match self {
            Self::Session {
                runtime_dsl_version,
                ..
            }
            | Self::SceneVisit {
                runtime_dsl_version,
                ..
            }
            | Self::Playback {
                runtime_dsl_version,
                ..
            }
            | Self::Chat {
                runtime_dsl_version,
                ..
            }
            | Self::TutorQa {
                runtime_dsl_version,
                ..
            }
            | Self::QuizAttempt {
                runtime_dsl_version,
                ..
            } => runtime_dsl_version,
        }
    }
}

/// Error for a malformed JSONL line. Carries the 1-based line number and the
/// stream identifier, but never the line content itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonLineError {
    /// Stream identifier (file name or logical name).
    pub source: String,
    /// 1-based line number.
    pub line: usize,
    /// Parse failure description (may contain JSON parser wording but not the
    /// offending line).
    pub message: String,
}

impl fmt::Display for JsonLineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "oc-format: bad JSONL line {} in {}: {}",
            self.line, self.source, self.message
        )
    }
}

impl std::error::Error for JsonLineError {}

/// Append-only JSONL record log.
#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeLog {
    /// Logical stream name used in error messages (e.g. `runtime/session.jsonl`).
    pub source: String,
    /// Raw content, always ending with `\n` (or empty).
    content: String,
}

impl RuntimeLog {
    /// Create an empty log for the given logical stream name.
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            content: String::new(),
        }
    }

    /// Create a log from existing JSONL content.
    ///
    /// Existing bytes are preserved exactly. A trailing newline is only added
    /// by [`RuntimeLog::append`]; this constructor does not rewrite history.
    pub fn from_content(source: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            content: content.into(),
        }
    }

    /// Append one record as a JSON line.
    ///
    /// If the current content is non-empty and does not end with `\n`, a
    /// newline is inserted first so every line stays one JSON object. Old
    /// lines are never modified.
    pub fn append(&mut self, record: &RuntimeRecord) -> FormatResult<()> {
        if self.requires_fixup_before_append() {
            self.content.push('\n');
        }
        let line = serde_json::to_string(record)?;
        self.content.push_str(&line);
        self.content.push('\n');
        Ok(())
    }

    /// Whether the log currently ends with a newline or is empty.
    fn requires_fixup_before_append(&self) -> bool {
        !self.content.is_empty() && !self.content.ends_with('\n')
    }

    /// Raw bytes of the log (preserving the exact stored content).
    pub fn as_bytes(&self) -> &[u8] {
        self.content.as_bytes()
    }

    /// Iterate records in file order, yielding errors with 1-based line
    /// numbers and the stream identifier for malformed lines.
    pub fn iter_records(&self) -> impl Iterator<Item = Result<RuntimeRecord, JsonLineError>> + '_ {
        self.content
            .split('\n')
            .enumerate()
            .filter_map(|(i, line)| {
                let trimmed = line.trim_end_matches('\r');
                if trimmed.trim().is_empty() {
                    return None;
                }
                Some((i + 1, trimmed))
            })
            .map(|(line_no, line)| {
                serde_json::from_str::<RuntimeRecord>(line).map_err(|e| JsonLineError {
                    source: self.source.clone(),
                    line: line_no,
                    message: e.to_string(),
                })
            })
    }
}

/// Event type Display helper (snake_case).
impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Session => "session",
            Self::SceneVisit => "scene_visit",
            Self::Playback => "playback",
            Self::Chat => "chat",
            Self::TutorQa => "tutor_qa",
            Self::QuizAttempt => "quiz_attempt",
        };
        f.write_str(s)
    }
}

#[cfg(test)]
mod runtime_tests;
