# Bundled OpenMAIC JSON Schemas

Verbatim copies of the upstream `@openmaic/dsl` build outputs, embedded at
compile time by `crates/oc-mcp/src/schemas.rs` and published as the
`inputSchema` of the MCP course tools.

- Source: <https://github.com/THU-MAIC/OpenMAIC>, tag `v0.3.2`
  (commit `673af15`), released 2026-08-14 under MIT.
- `stage.schema.json` — SHA-256 `7b56c569…` (full hash recorded in
  `docs/openmaic-compatibility.md`), root definition `Stage`.
- `scene.schema.json` — SHA-256 `8bad3aee…`, root definition
  `SerializedScene`.

These files are the same artifacts as
`crates/oc-dsl/tests/fixtures/openmaic/*.schema.json`; a contract test
asserts the two copies stay identical so the published tool schema can
never drift from the schema our serde types were ported from. Do not edit
them by hand — refresh both locations together from the pinned upstream
tag and update `docs/openmaic-compatibility.md` hashes in the same change.
