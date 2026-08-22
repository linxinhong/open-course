//! Unit tests for the version envelope + migration ladder.

use serde_json::{json, Value};

use super::{
    compare_versions, dsl_version_of, is_well_formed_dsl_version, migrate, migrate_runtime,
    needs_migration, needs_runtime_migration, runtime_dsl_version_of, DSL_VERSION, DSL_VERSION_KEY,
    RUNTIME_DSL_VERSION, RUNTIME_DSL_VERSION_KEY, UNVERSIONED_DSL_VERSION,
};

fn object(fields: &[(&str, Value)]) -> Value {
    let mut map = serde_json::Map::new();
    for (k, v) in fields {
        map.insert((*k).to_string(), v.clone());
    }
    Value::Object(map)
}

#[test]
fn well_formed_version_validation() {
    assert!(is_well_formed_dsl_version("0.1.0"));
    assert!(is_well_formed_dsl_version("1.2.3"));
    assert!(!is_well_formed_dsl_version("1.2"));
    assert!(!is_well_formed_dsl_version("1.2.3.4"));
    assert!(!is_well_formed_dsl_version("a.b.c"));
    assert!(!is_well_formed_dsl_version(""));
}

#[test]
fn compare_versions_orders() {
    assert_eq!(compare_versions("0.0.0", "0.1.0"), std::cmp::Ordering::Less);
    assert_eq!(
        compare_versions("0.1.0", "0.1.0"),
        std::cmp::Ordering::Equal
    );
    assert_eq!(
        compare_versions("9.9.9", "0.1.0"),
        std::cmp::Ordering::Greater
    );
}

#[test]
fn dsl_version_of_envelope_rules() {
    // Non-objects read as the unversioned epoch on every line.
    assert_eq!(
        dsl_version_of(&Value::Null).unwrap(),
        UNVERSIONED_DSL_VERSION
    );
    assert_eq!(
        dsl_version_of(&json!("str")).unwrap(),
        UNVERSIONED_DSL_VERSION
    );
    assert_eq!(
        dsl_version_of(&json!([1, 2])).unwrap(),
        UNVERSIONED_DSL_VERSION
    );

    // Unstamped object → legacy epoch.
    let unstamped = object(&[("id", json!("s"))]);
    assert_eq!(dsl_version_of(&unstamped).unwrap(), UNVERSIONED_DSL_VERSION);

    // Stamped → read through.
    let stamped = object(&[(DSL_VERSION_KEY, json!(DSL_VERSION))]);
    assert_eq!(dsl_version_of(&stamped).unwrap(), DSL_VERSION);

    // Malformed stamp → typed error.
    let malformed = object(&[(DSL_VERSION_KEY, json!("two"))]);
    assert!(matches!(
        dsl_version_of(&malformed),
        Err(super::super::VersionError::MalformedStamp { .. })
    ));

    // Cross-line envelope (runtime stamp only) → typed error.
    let cross = object(&[(RUNTIME_DSL_VERSION_KEY, json!(RUNTIME_DSL_VERSION))]);
    assert!(matches!(
        dsl_version_of(&cross),
        Err(super::super::VersionError::CrossLine { .. })
    ));
}

#[test]
fn runtime_version_line_has_no_epoch() {
    // Wholly-unstamped object → NoRuntimeEpoch (no legacy lift on this line).
    let unstamped = object(&[("id", json!("s"))]);
    assert!(matches!(
        runtime_dsl_version_of(&unstamped),
        Err(super::super::VersionError::NoRuntimeEpoch)
    ));
    assert!(matches!(
        migrate_runtime(&unstamped),
        Err(super::super::VersionError::NoRuntimeEpoch)
    ));

    // A non-object is not an aggregate on either line.
    assert_eq!(
        runtime_dsl_version_of(&Value::Null).unwrap(),
        UNVERSIONED_DSL_VERSION
    );

    // Current runtime stamp reads through and needs no migration.
    let current = object(&[(RUNTIME_DSL_VERSION_KEY, json!(RUNTIME_DSL_VERSION))]);
    assert_eq!(
        runtime_dsl_version_of(&current).unwrap(),
        RUNTIME_DSL_VERSION
    );
    assert!(!needs_runtime_migration(&current).unwrap());

    // Cross-line (document stamp only) → typed error.
    let cross = object(&[(DSL_VERSION_KEY, json!(DSL_VERSION))]);
    assert!(matches!(
        runtime_dsl_version_of(&cross),
        Err(super::super::VersionError::CrossLine { .. })
    ));
}

#[test]
fn needs_migration_predicate_mirrors_runner() {
    // Legacy document → needs migration.
    let legacy = object(&[("id", json!("s"))]);
    assert!(needs_migration(&legacy).unwrap());
    // Current → no.
    let current = object(&[(DSL_VERSION_KEY, json!(DSL_VERSION))]);
    assert!(!needs_migration(&current).unwrap());
    // Newer -> no (the runner refuses it; it is never downgraded).
    let newer = object(&[(DSL_VERSION_KEY, json!("9.9.9"))]);
    assert!(!needs_migration(&newer).unwrap());
    // Non-object → no.
    assert!(!needs_migration(&Value::Null).unwrap());
}

#[test]
fn migrate_is_idempotent_and_refuses_newer() {
    let legacy = object(&[("id", json!("s")), ("name", json!("n"))]);
    let migrated = migrate(&legacy).unwrap();
    // The legacy document was stamped without reshaping its payload.
    assert_eq!(migrated[DSL_VERSION_KEY], DSL_VERSION);
    assert_eq!(migrated["id"], "s");
    assert_eq!(migrated["name"], "n");
    // Idempotent: migrating the result is a no-op.
    assert_eq!(migrate(&migrated).unwrap(), migrated);
    // Never mutates the input.
    assert!(!legacy.as_object().unwrap().contains_key(DSL_VERSION_KEY));

    // Newer document is refused, never handed back for the caller to persist.
    let newer = object(&[(DSL_VERSION_KEY, json!("9.9.9")), ("id", json!("s"))]);
    assert!(matches!(
        migrate(&newer),
        Err(super::super::VersionError::NewerThanTarget { .. })
    ));
    // The runtime line refuses newer the same way.
    let newer_runtime = object(&[(RUNTIME_DSL_VERSION_KEY, json!("9.9.9"))]);
    assert!(matches!(
        migrate_runtime(&newer_runtime),
        Err(super::super::VersionError::NewerThanTarget { .. })
    ));
}

#[test]
fn oversized_numeric_stamp_compares_newer_and_is_refused() {
    // Digit-only stamps beyond u64 are well-formed and must saturate to
    // "newer", never wrap toward legacy (which would make them look
    // migratable/writable).
    let huge = "99999999999999999999.0.0";
    assert!(is_well_formed_dsl_version(huge));
    assert_eq!(
        compare_versions(huge, DSL_VERSION),
        std::cmp::Ordering::Greater
    );
    let doc = object(&[(DSL_VERSION_KEY, json!(huge)), ("id", json!("s"))]);
    assert!(!needs_migration(&doc).unwrap());
    assert!(matches!(
        migrate(&doc),
        Err(super::super::VersionError::NewerThanTarget { .. })
    ));

    // One past u64::MAX on a later part saturates the same way.
    let over_minor = "0.18446744073709551616.0";
    assert_eq!(
        compare_versions(over_minor, DSL_VERSION),
        std::cmp::Ordering::Greater
    );
    let doc = object(&[(DSL_VERSION_KEY, json!(over_minor)), ("id", json!("s"))]);
    assert!(matches!(
        migrate(&doc),
        Err(super::super::VersionError::NewerThanTarget { .. })
    ));
}

#[test]
fn migrate_fails_loud_on_no_path_and_malformed_stamp() {
    // Unknown old version with no ladder step → typed error.
    let orphan = object(&[(DSL_VERSION_KEY, json!("0.0.5"))]);
    assert!(matches!(
        migrate(&orphan),
        Err(super::super::VersionError::NoMigrationPath { .. })
    ));

    // Malformed stamp → typed error, not a guess.
    let malformed = object(&[(DSL_VERSION_KEY, json!("two"))]);
    assert!(matches!(
        migrate(&malformed),
        Err(super::super::VersionError::MalformedStamp { .. })
    ));
}
