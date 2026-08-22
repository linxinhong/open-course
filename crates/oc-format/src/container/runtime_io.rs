//! Runtime JSONL integration: the append-only bridge between
//! [`crate::runtime::RuntimeLog`] and the `.cr` container.
//!
//! `runtime/*.jsonl` entries are raw bytes inside the container. The only
//! public mutation path is [`Container::append_runtime_record`]; the save
//! path additionally enforces that every runtime entry still starts with
//! the exact bytes it carried at load (or first-append) time, so the
//! append-only learning-record contract (workspace invariant 8) is enforced
//! rather than conventional.

use crate::error::{FormatError, FormatResult};
use crate::manifest::RUNTIME_DIR;
use crate::runtime::{RuntimeLog, RuntimeRecord};

use super::{is_safe_entry_stem, Container, RawEntry};

impl Container {
    /// Read the runtime log for `source` (a bare stream name such as
    /// `visit`; the entry is `runtime/<source>.jsonl`).
    ///
    /// A missing stream reads as an empty log. Existing bytes are never
    /// rewritten; a stream that is not valid UTF-8 is a typed error rather
    /// than a lossy conversion (which would silently corrupt history).
    pub fn runtime_log(&self, source: &str) -> FormatResult<RuntimeLog> {
        let name = runtime_entry_name(source)?;
        match self.entry_bytes(&name) {
            None => Ok(RuntimeLog::new(name)),
            Some(bytes) => {
                let content = std::str::from_utf8(bytes).map_err(|_| FormatError::InvalidJson {
                    entry: name.clone(),
                    message: "runtime log is not valid UTF-8".to_string(),
                })?;
                Ok(RuntimeLog::from_content(name, content))
            }
        }
    }

    /// Bare source names of every runtime stream in the container.
    pub fn runtime_sources(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.name.starts_with(RUNTIME_DIR))
            .filter_map(|e| e.name.strip_prefix(RUNTIME_DIR))
            .filter_map(|s| s.strip_suffix(".jsonl"))
            .map(str::to_string)
            .collect()
    }

    /// Append one record to the `runtime/<source>.jsonl` stream, creating
    /// the stream when it does not exist.
    ///
    /// This is the only way runtime bytes change. Existing lines are
    /// preserved byte-for-byte in order; the save path refuses a container
    /// whose runtime entries were touched by anything else.
    pub fn append_runtime_record(
        &mut self,
        source: &str,
        record: &RuntimeRecord,
    ) -> FormatResult<()> {
        let name = runtime_entry_name(source)?;
        let mut log = self.runtime_log(source)?;
        // Freeze the pre-append bytes as the append-only baseline for a
        // stream the container has not seen before.
        self.runtime_baseline
            .entry(name.clone())
            .or_insert_with(|| log.as_bytes().to_vec());
        log.append(record)?;
        let bytes = log.as_bytes().to_vec();
        match self.entries.iter_mut().find(|e| e.name == name) {
            Some(entry) => entry.bytes = Some(bytes),
            None => self.entries.push(RawEntry {
                name,
                bytes: Some(bytes),
            }),
        }
        Ok(())
    }
}

/// Map a bare source name to its `runtime/<source>.jsonl` entry name.
fn runtime_entry_name(source: &str) -> FormatResult<String> {
    if !is_safe_entry_stem(source) {
        return Err(FormatError::InvalidRuntimeSource {
            stream: source.to_string(),
        });
    }
    Ok(format!("{RUNTIME_DIR}{source}.jsonl"))
}
