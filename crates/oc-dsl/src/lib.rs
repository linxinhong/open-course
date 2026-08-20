//! Course DSL contract: `Stage` / `Scene` / `Action` document types aligned
//! with the `@openmaic/dsl` JSON Schema, plus the pure
//! validate / normalize / migrate function families.
//!
//! Boundary: no IO, no async. Dependency whitelist is
//! serde / serde_json / thiserror — see workspace `CLAUDE.md` invariant 1.
