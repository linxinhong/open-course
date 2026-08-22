//! DSL version envelope + migration ladder.
//!
//! Ported from `@openmaic/dsl` `src/version.ts` (v0.7.0, MIT). The DSL version
//! identifies the shape of the *serialized* document contract so persisted
//! documents can be migrated forward as the schema evolves; it is independent
//! of the crate version. The runtime line (`runtimeDslVersion`) versions a
//! separate on-disk shape (runtime sessions) and is mechanically disjoint from
//! the document line (`dslVersion`).
//!
//! The runners are pure and fail-loud: they never mutate their input, never
//! touch a newer-stamped document (refusing with a typed error instead), and
//! throw typed [`VersionError`]s on corrupt envelopes (malformed stamp,
//! ambiguous cross-line envelope, or an unstamped object on the no-epoch
//! runtime line). A non-object is not a migratable aggregate and is returned
//! unchanged.

use std::cmp::Ordering;

use serde_json::Value;

use crate::error::VersionError;

/// Current version of the serialized document contract.
pub const DSL_VERSION: &str = "0.1.0";

/// Version a document is treated as when it carries no `dslVersion` stamp:
/// everything written before the version field existed.
pub const UNVERSIONED_DSL_VERSION: &str = "0.0.0";

/// First shipped serialized-contract version — a pinned literal, not the
/// moving [`DSL_VERSION`]. Migration endpoints must be immutable.
pub const INITIAL_DSL_VERSION: &str = "0.1.0";

/// Envelope field carrying the serialized-contract version on a document.
pub const DSL_VERSION_KEY: &str = "dslVersion";

/// Envelope field carrying the serialized-contract version on a runtime
/// session — mechanically disjoint from [`DSL_VERSION_KEY`] so the two ladders
/// can never read or consume each other's stamps.
pub const RUNTIME_DSL_VERSION_KEY: &str = "runtimeDslVersion";

/// Current version of the serialized runtime contract.
pub const RUNTIME_DSL_VERSION: &str = "0.1.0";

/// First shipped runtime-contract version — a pinned literal. The runtime line
/// starts here: it has no unversioned epoch, so [`RUNTIME_DSL_MIGRATIONS`]
/// ships empty.
pub const INITIAL_RUNTIME_DSL_VERSION: &str = "0.1.0";

/// A pure, synchronous transform from one DSL version to the next. Transforms
/// MUST be side-effect free; the runner stamps the `to` version, so a transform
/// need only reshape the payload.
pub struct DslMigration {
    /// Version this migration upgrades *from*.
    pub from: &'static str,
    /// Version this migration upgrades *to*.
    pub to: &'static str,
    /// Pure upgrade transform.
    pub migrate: fn(Value) -> Value,
}

fn noop_migrate(doc: Value) -> Value {
    doc
}

/// Ordered migration ladder for the document line. The first entry stamps
/// legacy (pre-`dslVersion`) documents up to [`INITIAL_DSL_VERSION`]; it is a
/// no-op *transform* because the current on-disk shape already is `0.1.0`.
pub const DSL_MIGRATIONS: &[DslMigration] = &[DslMigration {
    from: UNVERSIONED_DSL_VERSION,
    to: INITIAL_DSL_VERSION,
    migrate: noop_migrate,
}];

/// Ordered migration ladder for the runtime line — independent of
/// [`DSL_MIGRATIONS`], and deliberately empty: the runtime envelope is brand
/// new and stamped at write time, so there is no pre-versioning runtime data
/// to lift.
pub const RUNTIME_DSL_MIGRATIONS: &[DslMigration] = &[];

/// A well-formed `x.y.z` version: exactly three non-negative integer parts.
pub fn is_well_formed_dsl_version(value: &str) -> bool {
    let parts: Vec<&str> = value.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

fn is_object(value: &Value) -> bool {
    matches!(value, Value::Object(_))
}

/// Parse a validated `x.y.z` version into numeric parts. Only call on values
/// that passed [`is_well_formed_dsl_version`].
///
/// Overflowing numeric parts saturate to `u64::MAX` rather than wrapping to
/// `0`: a stamp like `99999999999999999999.0.0` is well-formed (digits only)
/// and must compare as *newer* than any real version, never as legacy `0.0.0`
/// (which would make a future document look migratable/writable).
fn parse_version(value: &str) -> (u64, u64, u64) {
    let mut parts = value.split('.');
    let x = parts.next().unwrap_or("0").parse().unwrap_or(u64::MAX);
    let y = parts.next().unwrap_or("0").parse().unwrap_or(u64::MAX);
    let z = parts.next().unwrap_or("0").parse().unwrap_or(u64::MAX);
    (x, y, z)
}

/// Pure semver-ish compare over `x.y.z`. Returns [`Ordering::Less`], `Equal`,
/// or `Greater`.
///
/// Inputs that are not well-formed (missing or non-numeric parts) compare
/// conservatively as *newer*: version gates use this ordering, and refusing to
/// write a strange stamp is always safer than treating it as legacy.
pub fn compare_versions(a: &str, b: &str) -> Ordering {
    parse_version(a).cmp(&parse_version(b))
}

/// Read the version a document was written at from its envelope field.
///
/// Mirror of `@openmaic/dsl`'s private `versionOf`:
/// - a non-object is not an aggregate and reads as [`UNVERSIONED_DSL_VERSION`];
/// - an object with neither line's stamp is legacy data (lifted from
///   `legacy_version`) when the line has an unversioned epoch, or throws
///   [`VersionError::NoRuntimeEpoch`] when it does not;
/// - a present-but-malformed stamp throws [`VersionError::MalformedStamp`];
/// - an object carrying the sibling line's stamp but not its own throws
///   [`VersionError::CrossLine`].
fn version_of(
    doc: &Value,
    key: &'static str,
    other_key: &'static str,
    legacy_version: Option<&'static str>,
) -> Result<String, VersionError> {
    if !is_object(doc) {
        return Ok(UNVERSIONED_DSL_VERSION.to_string());
    }
    let object = doc.as_object().expect("checked object above");
    match object.get(key) {
        None => {
            if object.contains_key(other_key) {
                return Err(VersionError::CrossLine { key, other_key });
            }
            match legacy_version {
                Some(legacy) => Ok(legacy.to_string()),
                None => Err(VersionError::NoRuntimeEpoch),
            }
        }
        Some(Value::String(raw)) if is_well_formed_dsl_version(raw) => Ok(raw.clone()),
        Some(raw) => Err(VersionError::MalformedStamp {
            key,
            raw: raw.to_string(),
        }),
    }
}

/// Read the serialized *document* contract version a document was written at,
/// from its `dslVersion` envelope field. An authoritative read: it applies
/// every envelope rule (unstamped, malformed-stamp, and the cross-line throw
/// on an ambiguous envelope).
pub fn dsl_version_of(doc: &Value) -> Result<String, VersionError> {
    version_of(
        doc,
        DSL_VERSION_KEY,
        RUNTIME_DSL_VERSION_KEY,
        Some(UNVERSIONED_DSL_VERSION),
    )
}

/// Read the serialized *runtime* contract version a session was written at,
/// from its `runtimeDslVersion` envelope field. Same rules as
/// [`dsl_version_of`], except the runtime line has no unversioned epoch, so an
/// unstamped object throws [`VersionError::NoRuntimeEpoch`] rather than
/// reading as `0.0.0`.
pub fn runtime_dsl_version_of(doc: &Value) -> Result<String, VersionError> {
    version_of(doc, RUNTIME_DSL_VERSION_KEY, DSL_VERSION_KEY, None)
}

/// True when `doc` is a migratable document written at an older version than
/// [`DSL_VERSION`]. Mirrors [`migrate`] on every input — `false` for a
/// non-object, the same cross-line throw for an ambiguous envelope — so the
/// two never disagree.
pub fn needs_migration(doc: &Value) -> Result<bool, VersionError> {
    if !is_object(doc) {
        return Ok(false);
    }
    let version = version_of(
        doc,
        DSL_VERSION_KEY,
        RUNTIME_DSL_VERSION_KEY,
        Some(UNVERSIONED_DSL_VERSION),
    )?;
    Ok(compare_versions(&version, DSL_VERSION) == Ordering::Less)
}

/// True when `doc` is a runtime session written at an older version than
/// [`RUNTIME_DSL_VERSION`]. The runtime-line counterpart of
/// [`needs_migration`]: reads `runtimeDslVersion` and pairs with
/// [`migrate_runtime`].
pub fn needs_runtime_migration(doc: &Value) -> Result<bool, VersionError> {
    if !is_object(doc) {
        return Ok(false);
    }
    let version = version_of(doc, RUNTIME_DSL_VERSION_KEY, DSL_VERSION_KEY, None)?;
    Ok(compare_versions(&version, RUNTIME_DSL_VERSION) == Ordering::Less)
}

/// Purely stamp an aggregate's version onto envelope `key`, returning a new
/// object (never mutating the input).
fn stamp_version(doc: Value, version: &str, key: &'static str) -> Value {
    match doc {
        Value::Object(mut map) => {
            map.insert(key.to_string(), Value::String(version.to_string()));
            Value::Object(map)
        }
        other => other,
    }
}

/// Shared ladder runner behind [`migrate`] and [`migrate_runtime`]. The
/// walk / stamp / fail-loud mechanism is identical for both version lines;
/// only the ladder, target, own key, sibling key, and legacy handling differ.
///
/// Cross-line guard: an aggregate carrying the *sibling* line's stamp but not
/// its own throws [`VersionError::CrossLine`] (via [`version_of`]) — walking
/// the ladder over it would mangle a misrouted aggregate, while returning it
/// unchanged would permanently orphan a stray-foreign-stamp case from its own
/// line.
fn run_ladder(
    doc: &Value,
    ladder: &[DslMigration],
    target: &str,
    key: &'static str,
    other_key: &'static str,
    legacy_version: Option<&'static str>,
) -> Result<Value, VersionError> {
    if !is_object(doc) {
        return Ok(doc.clone());
    }

    let mut version = version_of(doc, key, other_key, legacy_version)?;

    // Already current: idempotent no-op. Written ahead of us: refuse - handing
    // the document back untouched would let a caller persist a future-stamped
    // document through a "migration" call.
    match compare_versions(&version, target) {
        Ordering::Equal => return Ok(doc.clone()),
        Ordering::Greater => {
            return Err(VersionError::NewerThanTarget {
                found: version,
                target: target.to_string(),
            })
        }
        Ordering::Less => {}
    }

    let mut current = doc.clone();
    // Walk the ladder one step at a time; the bound guards against a malformed
    // (cyclic / non-advancing) registry so a bad entry can't spin forever.
    for _ in 0..=ladder.len() {
        if version == target {
            return Ok(current);
        }
        match ladder.iter().find(|m| m.from == version) {
            Some(next) => {
                let migrated = (next.migrate)(current);
                current = stamp_version(migrated, next.to, key);
                version = next.to.to_string();
            }
            None => {
                return Err(VersionError::NoMigrationPath {
                    from: version,
                    to: target.to_string(),
                });
            }
        }
    }

    Err(VersionError::LadderStuck {
        from: version,
        to: target.to_string(),
    })
}

/// Migrate a document forward to [`DSL_VERSION`].
///
/// - Idempotent: a document already at [`DSL_VERSION`] is returned unchanged.
/// - Never downgrades: a document stamped *newer* than [`DSL_VERSION`] is
///   refused with [`VersionError::NewerThanTarget`] rather than returned
///   untouched for the caller to persist.
/// - Fail-loud: throws a typed [`VersionError`] if the ladder has no
///   contiguous path up to [`DSL_VERSION`], or the stamp is malformed.
/// - Pure: never mutates the input.
pub fn migrate(doc: &Value) -> Result<Value, VersionError> {
    run_ladder(
        doc,
        DSL_MIGRATIONS,
        DSL_VERSION,
        DSL_VERSION_KEY,
        RUNTIME_DSL_VERSION_KEY,
        Some(UNVERSIONED_DSL_VERSION),
    )
}

/// Migrate a runtime session forward to [`RUNTIME_DSL_VERSION`], walking
/// [`RUNTIME_DSL_MIGRATIONS`] and stamping `runtimeDslVersion`. The exact
/// counterpart of [`migrate`] on the runtime line — with no unversioned epoch,
/// so a wholly-unstamped object throws [`VersionError::NoRuntimeEpoch`] rather
/// than being lifted.
pub fn migrate_runtime(doc: &Value) -> Result<Value, VersionError> {
    run_ladder(
        doc,
        RUNTIME_DSL_MIGRATIONS,
        RUNTIME_DSL_VERSION,
        RUNTIME_DSL_VERSION_KEY,
        DSL_VERSION_KEY,
        None,
    )
}

#[cfg(test)]
mod version_tests;
