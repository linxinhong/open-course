//! `.cr` ZIP container load/save.
//!
//! The container preserves:
//! - the raw JSON DOM of `manifest.json` and `stage.json` (unknown fields),
//! - a typed view over the known fields,
//! - every other ZIP entry byte-for-byte.
//!
//! Saving patches only the known JSON fields and re-emits untouched entries
//! unchanged, so unknown fields and unrelated entries survive a round trip.

use std::collections::BTreeMap;
use std::io::{Cursor, Read, Seek, Write};

use oc_dsl::{Course, Scene, Stage};
use serde_json::Value;

use crate::error::{FormatError, FormatResult};
use crate::manifest::{Manifest, MANIFEST_ENTRY, SCENES_DIR, STAGE_ENTRY};

/// Default maximum number of entries in a `.cr` archive.
pub const DEFAULT_MAX_ENTRIES: usize = 10_000;

/// Default maximum uncompressed size of a single entry (64 MiB).
pub const DEFAULT_MAX_ENTRY_SIZE: u64 = 64 * 1024 * 1024;

/// Default maximum total uncompressed size of the archive (512 MiB).
pub const DEFAULT_MAX_TOTAL_SIZE: u64 = 512 * 1024 * 1024;

/// Resource limits applied while reading a `.cr` archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Maximum number of ZIP entries.
    pub max_entries: usize,
    /// Maximum uncompressed size of one entry, in bytes.
    pub max_entry_size: u64,
    /// Maximum total uncompressed size of all entries, in bytes.
    pub max_total_size: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_entries: DEFAULT_MAX_ENTRIES,
            max_entry_size: DEFAULT_MAX_ENTRY_SIZE,
            max_total_size: DEFAULT_MAX_TOTAL_SIZE,
        }
    }
}

/// A raw ZIP entry kept byte-for-byte from the input archive.
#[derive(Debug, Clone)]
pub struct RawEntry {
    /// Entry name (directory entries end with `/`).
    pub name: String,
    /// Raw bytes, `None` for directory entries.
    pub bytes: Option<Vec<u8>>,
}

/// A `scenes/*.json` entry: the parsed JSON DOM with unknown fields
/// preserved. The typed [`Scene`] view is derived on demand.
#[derive(Debug, Clone)]
struct SceneEntry {
    /// Full entry name, e.g. `scenes/intro.json`.
    name: String,
    /// Raw JSON DOM of the scene document.
    raw: Value,
}

/// The loaded `.cr` container.
#[derive(Debug, Clone)]
pub struct Container {
    /// Raw JSON DOM of `manifest.json` (all fields preserved).
    pub manifest_raw: Value,
    /// Typed view over the known manifest fields.
    pub manifest: Manifest,
    /// Raw JSON DOM of `stage.json` (all fields preserved).
    pub stage_raw: Value,
    /// `scenes/*.json` entries, in archive order.
    scenes: Vec<SceneEntry>,
    /// Entries other than the core JSON documents, in archive order.
    pub entries: Vec<RawEntry>,
    /// Resource limits used during this load.
    pub limits: Limits,
}

impl Container {
    /// Load a `.cr` container from an in-memory byte slice.
    pub fn load(bytes: &[u8]) -> FormatResult<Self> {
        Self::load_with_limits(bytes, Limits::default())
    }

    /// Load a `.cr` container with explicit resource limits.
    pub fn load_with_limits(bytes: &[u8], limits: Limits) -> FormatResult<Self> {
        // Detect duplicate core entry names from the raw central directory.
        // The `zip` crate's read API silently collapses duplicate names, so
        // we check the bytes ourselves to give a stable error.
        detect_duplicate_entries(bytes)?;

        let mut archive = zip::ZipArchive::new(Cursor::new(bytes))
            .map_err(|e| FormatError::InvalidZip(e.to_string()))?;

        if archive.len() > limits.max_entries {
            return Err(FormatError::TooManyEntries {
                count: archive.len(),
                limit: limits.max_entries,
            });
        }

        let mut manifest_bytes: Option<Vec<u8>> = None;
        let mut stage_bytes: Option<Vec<u8>> = None;
        let mut scenes: Vec<SceneEntry> = Vec::new();
        let mut entries: Vec<RawEntry> = Vec::new();
        let mut total_size: u64 = 0;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i)?;
            let name = file.name().to_string();
            // Security: never allow `..` or absolute paths.
            if is_unsafe_name(&name) {
                return Err(FormatError::UnsafeEntryName(name));
            }

            if file.is_dir() {
                entries.push(RawEntry { name, bytes: None });
                continue;
            }

            if file.size() > limits.max_entry_size {
                return Err(FormatError::EntryTooLarge {
                    name,
                    size: file.size(),
                    limit: limits.max_entry_size,
                });
            }

            let mut buf = Vec::with_capacity(file.size() as usize);
            file.read_to_end(&mut buf)?;
            total_size = total_size.saturating_add(buf.len() as u64);
            if total_size > limits.max_total_size {
                return Err(FormatError::TotalSizeExceeded {
                    total: total_size,
                    limit: limits.max_total_size,
                });
            }

            match name.as_str() {
                MANIFEST_ENTRY => {
                    if manifest_bytes.is_some() {
                        return Err(FormatError::DuplicateManifest);
                    }
                    manifest_bytes = Some(buf);
                }
                STAGE_ENTRY => {
                    if stage_bytes.is_some() {
                        return Err(FormatError::DuplicateStage);
                    }
                    stage_bytes = Some(buf);
                }
                _ if is_scene_entry_name(&name) => {
                    if scenes.iter().any(|e| e.name == name) {
                        return Err(FormatError::DuplicateSceneEntry(name));
                    }
                    let raw: Value =
                        serde_json::from_slice(&buf).map_err(|e| FormatError::InvalidJson {
                            entry: name.clone(),
                            message: e.to_string(),
                        })?;
                    if !raw.is_object() {
                        return Err(FormatError::InvalidJson {
                            entry: name,
                            message: "expected a JSON object".to_string(),
                        });
                    }
                    scenes.push(SceneEntry { name, raw });
                }
                _ => entries.push(RawEntry {
                    name,
                    bytes: Some(buf),
                }),
            }
        }

        let manifest_raw = parse_json_entry(manifest_bytes.as_deref(), MANIFEST_ENTRY)?;
        let stage_raw = parse_json_entry(stage_bytes.as_deref(), STAGE_ENTRY)?;

        let manifest: Manifest = serde_json::from_value(manifest_raw.clone())?;

        Ok(Self {
            manifest_raw,
            manifest,
            stage_raw,
            scenes,
            entries,
            limits,
        })
    }

    /// Whether the loaded container can be saved by this build.
    ///
    /// A manifest stamped with a newer `formatVersion` returns `false`;
    /// such a container can still be inspected but never rewritten.
    pub fn is_writable(&self) -> bool {
        self.manifest.is_writable()
    }

    /// Replace the typed manifest and its raw JSON (keeps unknown fields).
    ///
    /// The new manifest must be writable by this build.
    pub fn set_manifest(&mut self, manifest: Manifest) -> FormatResult<()> {
        if !manifest.is_writable() {
            return Err(FormatError::NewerFormatVersion {
                found: manifest.format_version.clone(),
                supported: crate::manifest::WRITABLE_FORMAT_VERSION.to_string(),
            });
        }
        // Patch known fields onto the raw DOM so unknown fields survive.
        let new_value = serde_json::to_value(&manifest)?;
        merge_json(&mut self.manifest_raw, &new_value);
        self.manifest = manifest;
        Ok(())
    }

    /// Replace the typed stage and its raw JSON (keeps unknown fields).
    pub fn set_stage_json(&mut self, stage: &Value) -> FormatResult<()> {
        if !stage.is_object() {
            return Err(FormatError::InvalidJson {
                entry: STAGE_ENTRY.to_string(),
                message: "stage.json must be a JSON object".to_string(),
            });
        }
        merge_json(&mut self.stage_raw, stage);
        Ok(())
    }

    /// The typed stage document parsed from `stage.json`.
    pub fn stage(&self) -> FormatResult<Stage> {
        serde_json::from_value(self.stage_raw.clone()).map_err(|e| FormatError::InvalidJson {
            entry: STAGE_ENTRY.to_string(),
            message: e.to_string(),
        })
    }

    /// Replace the stage document, merge-patching the raw DOM so unknown
    /// fields survive.
    pub fn set_stage(&mut self, stage: &Stage) -> FormatResult<()> {
        let value = serde_json::to_value(stage)?;
        self.set_stage_json(&value)
    }

    /// All scenes, ordered by their display `order` (stable for ties).
    pub fn scenes(&self) -> FormatResult<Vec<Scene>> {
        let mut scenes = Vec::with_capacity(self.scenes.len());
        for entry in &self.scenes {
            scenes.push(parse_scene_entry(entry)?);
        }
        scenes.sort_by_key(|s| s.order);
        Ok(scenes)
    }

    /// Replace or insert a scene under `scenes/`, merge-patching the
    /// existing raw DOM so unknown fields survive. The scene id becomes the
    /// file stem; an existing entry carrying the same scene id keeps its
    /// original file name.
    pub fn set_scene(&mut self, scene: &Scene) -> FormatResult<()> {
        if !is_safe_entry_stem(&scene.id) {
            return Err(FormatError::InvalidSceneId {
                id: scene.id.clone(),
            });
        }
        let patch = serde_json::to_value(scene)?;
        let target_id = Value::String(scene.id.clone());
        for entry in &mut self.scenes {
            if entry.raw.get("id") == Some(&target_id) {
                merge_json(&mut entry.raw, &patch);
                return Ok(());
            }
        }
        let name = format!("{SCENES_DIR}{}.json", scene.id);
        self.scenes.push(SceneEntry { name, raw: patch });
        Ok(())
    }

    /// The whole course aggregate: typed stage plus ordered scenes.
    pub fn course(&self) -> FormatResult<Course> {
        Ok(Course::new(self.stage()?, self.scenes()?))
    }

    /// Raw JSON DOM of the scene entry carrying the given scene id
    /// (unknown fields visible; `None` when no such scene exists).
    pub fn scene_raw(&self, scene_id: &str) -> Option<&Value> {
        let target = Value::String(scene_id.to_string());
        self.scenes
            .iter()
            .find(|e| e.raw.get("id") == Some(&target))
            .map(|e| &e.raw)
    }

    /// Save the container to a byte vector.
    ///
    /// Returns an error (and does not partially write) when the loaded
    /// manifest is stamped with a newer format version.
    pub fn save(&self) -> FormatResult<Vec<u8>> {
        if !self.is_writable() {
            return Err(FormatError::NewerFormatVersion {
                found: self.manifest.format_version.clone(),
                supported: crate::manifest::WRITABLE_FORMAT_VERSION.to_string(),
            });
        }

        let mut cursor = Cursor::new(Vec::new());
        let mut writer = zip::ZipWriter::new(&mut cursor);

        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);

        // Deterministic order: core entries first, then scene documents in
        // archive order, then other entries in their original order
        // (raw-preserving).
        writer.start_file(MANIFEST_ENTRY, options)?;
        writer.write_all(&serde_json::to_vec(&self.manifest_raw)?)?;

        writer.start_file(STAGE_ENTRY, options)?;
        writer.write_all(&serde_json::to_vec(&self.stage_raw)?)?;

        for entry in &self.scenes {
            writer.start_file(&entry.name, options)?;
            writer.write_all(&serde_json::to_vec(&entry.raw)?)?;
        }

        for entry in &self.entries {
            if entry.name == MANIFEST_ENTRY || entry.name == STAGE_ENTRY {
                // Core entries are re-emitted above; skip duplicates that
                // somehow exist in the extras list (defensive).
                continue;
            }
            match &entry.bytes {
                Some(bytes) => {
                    writer.start_file(&entry.name, options)?;
                    writer.write_all(bytes)?;
                }
                None => {
                    // Directory entries
                    writer.add_directory(&entry.name, options)?;
                }
            }
        }

        writer.finish()?;
        Ok(cursor.into_inner())
    }
}

/// Load from a reader that implements `Read + Seek`.
pub fn load_from_reader<R: Read + Seek>(mut reader: R) -> FormatResult<Container> {
    let mut tmp = Vec::new();
    reader.read_to_end(&mut tmp)?;
    Container::load(&tmp)
}

/// Save to a writer.
pub fn save_to_writer<W: Write>(container: &Container, writer: &mut W) -> FormatResult<()> {
    let bytes = container.save()?;
    writer.write_all(&bytes)?;
    Ok(())
}

// ── helpers ────────────────────────────────────────────────────────────────

fn is_unsafe_name(name: &str) -> bool {
    name.is_empty()
        || name.starts_with('/')
        || name.starts_with('\\')
        || name.split(['/', '\\']).any(|part| part == "..")
        || name.chars().any(|c| c.is_control())
}

/// Whether `name` addresses a scene document (`scenes/<stem>.json` with a
/// non-empty single-component stem).
fn is_scene_entry_name(name: &str) -> bool {
    let Some(stem) = name.strip_prefix(SCENES_DIR) else {
        return false;
    };
    let Some(stem) = stem.strip_suffix(".json") else {
        return false;
    };
    !stem.is_empty() && !stem.contains('/') && !stem.contains('\\')
}

/// A safe single path component: non-empty, at most 128 bytes, limited to
/// ASCII letters, digits, `-` and `_`. A stem passing this check can never
/// escape its directory or smuggle separators into a derived entry name.
fn is_safe_entry_stem(stem: &str) -> bool {
    !stem.is_empty()
        && stem.len() <= 128
        && stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn parse_scene_entry(entry: &SceneEntry) -> FormatResult<Scene> {
    serde_json::from_value(entry.raw.clone()).map_err(|e| FormatError::InvalidJson {
        entry: entry.name.clone(),
        message: e.to_string(),
    })
}

/// Scan the ZIP central directory for duplicate core entry names
/// (`manifest.json`, `stage.json`, `scenes/*.json`).
///
/// The `zip` crate silently collapses duplicate names in its read API, so
/// we parse the central directory bytes ourselves to give a stable error.
fn detect_duplicate_entries(bytes: &[u8]) -> FormatResult<()> {
    let eocd = find_eocd(bytes)
        .ok_or_else(|| FormatError::InvalidZip("missing end of central directory".to_string()))?;
    // Total entries: 2-byte field at EOCD+10; central dir offset at EOCD+16.
    let entry_count = u16::from_le_bytes([bytes[eocd + 10], bytes[eocd + 11]]) as usize;
    let cd_offset = u32::from_le_bytes([
        bytes[eocd + 16],
        bytes[eocd + 17],
        bytes[eocd + 18],
        bytes[eocd + 19],
    ]) as usize;
    let mut manifest_seen = false;
    let mut stage_seen = false;
    let mut scene_names: Vec<&str> = Vec::new();

    let mut pos = cd_offset;
    for _ in 0..entry_count {
        if pos + 46 > bytes.len() {
            break;
        }
        if &bytes[pos..pos + 4] != b"PK\x01\x02" {
            break;
        }
        let name_len = u16::from_le_bytes([bytes[pos + 28], bytes[pos + 29]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[pos + 30], bytes[pos + 31]]) as usize;
        let comment_len = u16::from_le_bytes([bytes[pos + 32], bytes[pos + 33]]) as usize;
        if pos + 46 + name_len > bytes.len() {
            break;
        }
        let name = std::str::from_utf8(&bytes[pos + 46..pos + 46 + name_len])
            .map_err(|_| FormatError::InvalidZip("non-UTF-8 entry name".to_string()))?;
        match name {
            MANIFEST_ENTRY => {
                if manifest_seen {
                    return Err(FormatError::DuplicateManifest);
                }
                manifest_seen = true;
            }
            STAGE_ENTRY => {
                if stage_seen {
                    return Err(FormatError::DuplicateStage);
                }
                stage_seen = true;
            }
            _ if is_scene_entry_name(name) => {
                if scene_names.contains(&name) {
                    return Err(FormatError::DuplicateSceneEntry(name.to_string()));
                }
                scene_names.push(name);
            }
            _ => {}
        }
        pos += 46 + name_len + extra_len + comment_len;
    }

    Ok(())
}

/// Find the end-of-central-directory record (last `PK\x05\x06` in the file).
fn find_eocd(bytes: &[u8]) -> Option<usize> {
    let needle = b"PK\x05\x06";
    if bytes.len() < needle.len() {
        return None;
    }
    bytes
        .windows(needle.len())
        .rposition(|w| w == needle)
        .filter(|pos| bytes.len() - pos >= 22)
}

fn parse_json_entry(bytes: Option<&[u8]>, entry: &str) -> FormatResult<Value> {
    let bytes = match bytes {
        Some(b) => b,
        None => {
            return Err(match entry {
                MANIFEST_ENTRY => FormatError::MissingManifest,
                _ => FormatError::MissingStage,
            })
        }
    };
    let value: Value = serde_json::from_slice(bytes).map_err(|e| FormatError::InvalidJson {
        entry: entry.to_string(),
        message: e.to_string(),
    })?;
    if !value.is_object() {
        return Err(FormatError::InvalidJson {
            entry: entry.to_string(),
            message: "expected a JSON object".to_string(),
        });
    }
    Ok(value)
}

/// Merge `patch` into `target`, replacing values for keys that exist in both
/// and inserting new keys. Keys present only in `target` are preserved.
fn merge_json(target: &mut Value, patch: &Value) {
    if !matches!(target, Value::Object(_)) || !matches!(patch, Value::Object(_)) {
        *target = patch.clone();
        return;
    }
    let Value::Object(target_map) = target else {
        unreachable!("checked object above")
    };
    let Value::Object(patch_map) = patch else {
        unreachable!("checked object above")
    };
    for (key, value) in patch_map {
        match target_map.get_mut(key) {
            Some(existing) => {
                if existing.is_object() && value.is_object() {
                    merge_json(existing, value);
                } else {
                    *existing = value.clone();
                }
            }
            None => {
                target_map.insert(key.clone(), value.clone());
            }
        }
    }
}

// Keep `BTreeMap` import meaningful for deterministic future extension.
#[allow(dead_code)]
fn _sorted_entry_names(entries: &[RawEntry]) -> BTreeMap<&str, &RawEntry> {
    entries.iter().map(|e| (e.name.as_str(), e)).collect()
}

#[cfg(test)]
mod container_tests;
#[cfg(test)]
mod scenes_tests;
