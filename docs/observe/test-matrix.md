# M0 Test Matrix

> Owner: M0-08 independent test audit
> Date: 2026-08-21
> Scope: M0 modules only — `oc-dsl`, `oc-format`, boundary scripts.

Every row traces back to a requirement source (task card, `AGENTS.md` invariant,
or `docs/design.md` section). Status legend:

- **Pass** — automated test exists and passes.
- **Fail** — automated test exists and fails (blocker; see defect note).
- **Blocked** — cannot test yet (external reason documented).
- **Missing** — no test yet; must be explained or added.

## 1. DSL contract tests

Source: M0-02, M0-03 task cards; `@openmaic/dsl` schema (M0-01).

| # | Behavior | Requirement | Test file / name | Status |
|---|----------|-------------|------------------|--------|
| 1.1 | Upstream fixture Stage deserializes | M0-01 fixture; M0-02 card | `crates/oc-dsl/tests/core_types.rs::stage_fixture_deserializes` | Pass |
| 1.2 | Slide scene fixture deserializes | M0-01 fixture; M0-02 card | `core_types.rs::slide_scene_fixture_deserializes` | Pass |
| 1.3 | Quiz scene fixture deserializes | M0-01 fixture; M0-02 card | `core_types.rs::quiz_scene_fixture_deserializes` | Pass |
| 1.4 | All 21 action types round-trip | M0-02 card §3.3 | `core_types.rs::action_fixture_covers_all_contract_actions` | Pass |
| 1.5 | Round-trip wire fidelity (camelCase) | M0-02 card §2 | `core_types.rs::fixtures_round_trip_to_identical_json_value` | Pass |
| 1.6 | `contentRev` wire name/range/presence | M0-02 card §3.4 | `core_types.rs::content_rev_wire_name_presence_and_type` | Pass |
| 1.7 | Missing required fields → serde error | M0-02 card §5 | `core_types.rs::missing_required_fields_error_without_panicking` | Pass |
| 1.8 | Invalid enum tags → serde error, no panic | M0-02 card §5 | `core_types.rs::invalid_enum_tags_error_without_panicking` | Pass |
| 1.9 | Stage required fields validated | M0-03 card §行为要求1 | `validate/validate_tests.rs::validates_well_formed_stage`, `flags_empty_stage_id`, `flags_empty_stage_name` | Pass |
| 1.10 | Scene ID / stageId / title validated | M0-03 card §最小规则 | `validate_tests.rs::flags_empty_scene_id`, `flags_empty_stage_id_on_scene` | Pass |
| 1.11 | Negative `contentRev` rejected | M0-03 card §最小规则 | `validate_tests.rs::flags_negative_content_rev` | Pass |
| 1.12 | Scene type ↔ content mismatch rejected | M0-03 card §最小规则 | `validate_tests.rs::flags_type_content_mismatch` | Pass |
| 1.13 | Empty quiz rejected | M0-03 card §最小规则 | `validate_tests.rs::flags_empty_quiz` | Pass |
| 1.14 | Empty slide canvas id rejected | M0-03 card §最小规则 | `validate_tests.rs::flags_empty_canvas_id` | Pass |
| 1.15 | Duplicate scene IDs rejected | M0-03 card §最小规则 | `validate_tests.rs::flags_duplicate_scene_ids` | Pass |
| 1.16 | Action required fields validated | M0-03 card §最小规则 | `validate_tests.rs::flags_*` (8 tests) | Pass |
| 1.17 | Multiple issues collected, stable order | M0-03 card §行为要求1 | `validate_tests.rs::multiple_issues_collected`, `issue_order_is_stable` | Pass |
| 1.18 | Normalize deterministic + idempotent | M0-03 card §行为要求2 | `normalize/normalize_tests.rs::normalize_is_idempotent` | Pass |
| 1.19 | Normalize records every change in report | M0-03 card §行为要求5 | `normalize_tests.rs::defaults_missing_content_rev` | Pass |
| 1.20 | Migrate old/current/newer paths | M0-03 card §最小规则/行为要求4 | `migrate/migrate_tests.rs::migrate_stage_stamps_version`, `migrate_is_idempotent`, `newer_version_is_rejected` | Pass |
| 1.21 | Version envelope rules (malformed/cross-line) | M0-03 card §最小规则 | `version/version_tests.rs::dsl_version_of_envelope_rules` | Pass |
| 1.22 | Pure functions: no input mutation | M0-03 card §行为要求6 | `normalize_tests.rs::normalize_does_not_mutate_input`, `migrate_tests.rs::migrate_does_not_mutate_input` | Pass |

## 2. `.cr` container tests

Source: M0-04 task card; `AGENTS.md` invariants 3 and 4.

| # | Behavior | Requirement | Test file / name | Status |
|---|----------|-------------|------------------|--------|
| 2.1 | Minimal valid `.cr` loads/saves | M0-04 card §必测矩阵 | `container/container_tests.rs::minimal_cr_loads_and_saves` | Pass |
| 2.2 | Stage unknown fields (deep) round-trip | M0-04 card §必测矩阵; invariant 3 | `container_tests.rs::stage_unknown_fields_survive_round_trip` | Pass |
| 2.3 | Manifest unknown fields round-trip | M0-04 card §必测矩阵; invariant 3 | `container_tests.rs::manifest_unknown_fields_survive_round_trip` | Pass |
| 2.4 | Untouched assets/prompts/viewer bytes kept | M0-04 card §必测矩阵 | `container_tests.rs::untouched_entries_keep_bytes` | Pass |
| 2.5 | Current version writable | M0-04 card §格式要求5 | `manifest_tests.rs::current_version_is_writable` | Pass |
| 2.6 | Newer version refuses save | M0-04 card §格式要求5; invariant 4 | `container_tests.rs::newer_format_version_rejects_save` | Pass |
| 2.7 | Missing manifest/stage errors | M0-04 card §格式要求6 | `container_tests.rs::missing_manifest_is_error`, `missing_stage_is_error` | Pass |
| 2.8 | Duplicate manifest/stage/scene entry errors | M0-04 card §格式要求6 | `container_tests.rs::duplicate_manifest_is_error`, `duplicate_stage_is_error`; `scenes_tests.rs::duplicate_scene_entry_is_error` | Pass |
| 2.9 | Bad JSON error | M0-04 card §格式要求6 | `container_tests.rs::bad_json_is_error` | Pass |
| 2.10 | Bad ZIP error (no panic) | M0-04 card §格式要求6 | `container_tests.rs::bad_zip_is_error` | Pass |
| 2.11 | Dangerous entry name (zip-slip) | M0-04 card §安全要求 | `container_tests.rs::unsafe_entry_name_is_error` | Pass |
| 2.12 | Entry size / count / total expanded-size limits | M0-04 card §安全要求; M0-08 §3 | `container_tests.rs::entry_size_limit_enforced`, `entry_count_limit_enforced`, `total_uncompressed_size_limit_is_enforced_for_compressed_input` | Pass |
| 2.13 | All errors are typed enums | M0-04 card §验收标准2 | compile-time (`FormatError`); no `Result<_, String>` in crate | Pass |

## 3. Runtime JSONL tests

Source: M0-05 task card; `AGENTS.md` invariant 8; `docs/design.md` §4.4.

| # | Behavior | Requirement | Test file / name | Status |
|---|----------|-------------|------------------|--------|
| 3.1 | All six event types serde round-trip | M0-05 card §验收标准1 | `runtime/runtime_tests.rs::all_six_event_types_round_trip` | Pass |
| 3.2 | Content records missing scene fields fail | M0-05 card §验收标准2 | `runtime_tests.rs::content_records_require_scene_fields_on_deserialization` | Pass |
| 3.3 | Session records exempt from scene fields (documented) | M0-05 card §数据契约2 | `runtime_tests.rs::session_records_do_not_require_scene` | Pass |
| 3.4 | Append keeps old lines + trailing newline | M0-05 card §验收标准3 | `runtime_tests.rs::append_keeps_old_lines_and_ends_with_newline` | Pass |
| 3.5 | Append fixes missing final newline | M0-05 card §数据契约4 | `runtime_tests.rs::append_fixes_missing_final_newline` | Pass |
| 3.6 | Bad line reports source + 1-based line, no content leak | M0-05 card §验收标准4 | `runtime_tests.rs::bad_line_reports_line_number_without_content` | Pass |
| 3.7 | Mixed `contentRev` records readable, old bytes untouched | M0-05 card §验收标准5 | `runtime_tests.rs::mixed_versions_are_readable_and_unmodified` | Pass |
| 3.8 | No update/delete/replace API exposed | M0-05 card §验收标准6; invariant 8 | Public API review (`RuntimeLog` has only `append`) | Pass |
| 3.9 | Empty log safe | M0-05 card §8 (空文件) | `runtime_tests.rs::empty_log_has_no_records` | Pass |
| 3.10 | `runtimeDslVersion` required on every record | DSL runtime version line; compatibility §5 | `runtime_tests.rs::every_runtime_record_requires_a_runtime_contract_stamp` | Pass |

## 4. Engineering gate negative tests

Source: M0-06 task card; `AGENTS.md` invariants 1, 5, 6, 7.

| # | Gate | Violation injected | Expected | Status |
|---|------|--------------------|----------|--------|
| 4.1 | `check-dsl-deps.sh` | non-whitelist dep in `oc-dsl/Cargo.toml` | non-zero + reason | Pass (`tools/tests/check-gates.sh`) |
| 4.2 | `check-dsl-deps.sh` | `tokio::` / `std::fs` in `oc-dsl/src` | non-zero + reason | Pass (`tools/tests/check-gates.sh`) |
| 4.3 | `check-cli-thin.sh` | `oc-cli` depends on `oc-dsl` | non-zero + reason | Pass (`tools/tests/check-gates.sh`) |
| 4.4 | `check-cli-thin.sh` | `oc-cli/src` imports `oc_generate::` | non-zero + reason | Pass (`tools/tests/check-gates.sh`) |
| 4.5 | `check-file-size.sh` | 801-line untracked `.rs` file | non-zero + path + line count | Pass (`tools/tests/check-gates.sh`) |
| 4.6 | `check-version-sync.sh` | crate declares `version = "9.9.9"` | non-zero + reason | Pass (`tools/tests/check-gates.sh`) |
| 4.7 | `check-typed-errors.sh` | untracked `Result<(), String>` source | non-zero + location | Pass (`tools/tests/check-gates.sh`) |
| 4.8 | `check-all.sh` | clean workspace | zero + all OK | Pass |

`tools/tests/check-gates.sh` executes every negative case against temporary
workspaces without touching this checkout.

## 5. Architecture invariants evidence

| Invariant | Positive evidence | Negative evidence |
|-----------|-------------------|-------------------|
| 1 — oc-dsl IO-free / deps whitelist | `tools/check-dsl-deps.sh` passes on clean tree | 4.1 / 4.2 |
| 3 — raw-preserving writes | 2.2, 2.3, 2.4 | corrupted-input tests 2.9–2.11 |
| 4 — newer version refuses write | 2.5, 2.6 | 2.6 (refusal path) |
| 7 — ≤800 lines per `.rs` | `tools/check-file-size.sh` passes | 4.5 |
| 8 — runtime append-only | 3.4, 3.7 | API review 3.8 |

## Defect log

| ID | Description | Minimal repro | Owner | Status |
|----|-------------|---------------|-------|--------|
| — | No open defects | — | — | — |

## Summary

- Pass: 57 rows
- Fail: 0
- Blocked: 0
- Missing: 0

All non-blocking Rust tests are deterministic, offline-capable, and independent
of execution order (no shared mutable state, no system clock, no network).

## M1 Agent-owned authoring acceptance (2026-08-22)

| Behavior | Evidence | Status |
|---|---|---|
| Tool registry is exactly create/get/apply/validate | `agent_authoring_registry_contains_exactly_four_tools` | Pass |
| Structured Stage + slide/quiz batch reloads valid | `agent_authoring_create_and_batch_apply_reload_valid_course` | Pass |
| Targeted get is ordered and read-only | `agent_authoring_get_is_targeted_ordered_and_read_only` | Pass |
| Failed second operation rolls back whole batch | `agent_authoring_bad_second_operation_rolls_back_first` | Pass |
| Replace owns contentRev/revision semantics | `agent_authoring_replace_bumps_revision_and_content_revision` | Pass |
| Runtime, unknown Stage fields and other entries survive | `agent_authoring_replace_preserves_runtime_unknown_stage_and_other_entries` | Pass |
| CLI create/apply/get/validate round trip | `cli_agent_authoring_create_apply_get_validate_round_trip` | Pass |
| CLI failed batch preserves original bytes | `failed_batch_keeps_existing_course_bytes` | Pass |
| Shippable dependency tree contains no LLM/HTTP client | `cargo tree -p oc-cli` negative match | Pass |
| Current GitHub three-platform run | requires commit/push authorization | Blocked |

## M2 MCP stdio acceptance (2026-08-22)

| Behavior | Evidence | Status |
|---|---|---|
| Published binary serves the standard lifecycle | `crates/oc-cli/tests/mcp_agent.rs::mcp_agent_creates_edits_validates_and_rolls_back_over_stdio` | Pass |
| Agent lists exactly four tools, reads Stage, then applies nested Scene JSON | same black-box transcript | Pass |
| Failed two-operation batch leaves the course with two prior Scenes | same black-box transcript | Pass |
| stdout is JSON-RPC only and successful session writes no stderr | same black-box transcript | Pass |
| Current GitHub three-platform run | requires commit/push authorization | Blocked |
