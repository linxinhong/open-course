# AGENTS.md

Canonical rules for any agent working in this repository. Read this file
first, then `docs/design.md` (the canonical design doc, in Chinese) before
planning any non-trivial change.

## Project

open-course is a single-binary Rust program: an agent's course-authoring
companion. It turns any topic into a `.cr` (classroom) single-file course
that an agent can then prepare, teach, and tutor from. Primary interface is
MCP tools; the CLI is a thin shell over the same capabilities.

## Commands

```bash
cargo build              # builds only the shippable binary (default-members)
cargo test --workspace   # full test suite
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo deny check         # license / ban / advisory gates
```

Run `cargo check --workspace` (plus the tests covering your change) before
asking for a commit. Never commit a state that does not compile.

## Crate map

| Crate | Layer | Responsibility |
| --- | --- | --- |
| `oc-dsl` | contract | Course DSL types + validate/normalize/migrate. No IO, no async. |
| `oc-format` | format | `.cr` ZIP container I/O, manifest, runtime JSONL. Raw-preserving writes. |
| `oc-generate` | capability | LLM provider trait, prompt templates, generation state machine. |
| `oc-play` | capability | Action playback state machine + tutor context assembly. |
| `oc-analytics` | capability | Learning-behavior analytics over runtime JSONL: completion, engagement, mastery, participation. |
| `oc-export` | capability | Self-contained HTML (embedded viewer bundle) and OOXML pptx export. |
| `oc-mcp` | agent interface | MCP wire + tool registry. The logic center; validate-then-mutate. |
| `oc-cli` | agent interface | Thin-shell binary `opencourse`. No business logic. |

Dependency arrows point downward only; capability crates never depend on
each other — `oc-mcp` composes them.

## Key invariants

Each invariant lists its enforcement point. When you add one, add it here
and to `docs/design.md` §6.5 at the same time.

1. `oc-dsl` stays IO-free and async-free; dependency whitelist is
   serde/serde_json/thiserror only — enforced by `tools/check-dsl-deps.sh`
   (TODO M0) + `deny.toml` bans.
2. Write tools take `&self`, validate, and return a command; the caller
   applies it. A bad argument must never leave a half-mutated document.
3. `.cr` writes are raw-preserving: unknown fields survive a load/save
   round trip — enforced by `oc-format` round-trip tests with injected
   unknown fields.
4. A document stamped with a newer format version is rejected, never
   silently downgraded — enforced by `oc-format` version-gate tests.
5. Typed error enums everywhere (`thiserror`); `Result<_, String>` is
   forbidden. Error messages are part of the agent-facing API.
6. `oc-cli` contains no business logic — enforced by
   `tools/check-cli-thin.sh` (TODO M0).
7. No `.rs` file exceeds 800 lines; split into spine + sibling modules and
   re-export from the spine to keep import paths stable. Tests follow the
   same rule (`*_tests.rs` sibling, or `foo/tests/` when they outgrow it).
8. Runtime learning records are append-only — `oc-format` exposes an append
   API only (no update/delete), enforced by tests. Records carry
   `sceneId` + `contentRev` so they stay interpretable across content
   updates.

## Working agreements for agents

- **Small, atomic commits.** One commit = one coherent logical unit
  ("what + why" in the message). Doc decisions are their own commits —
  the history is a decision record that later agents read.
- **Conventional Commits.** Scope whitelist: `dsl`, `format`, `generate`,
  `play`, `analytics`, `export`, `mcp`, `cli`, `docs`, `ci`. English
  imperative subject. Never commit or push without the user's explicit
  go-ahead.
- **Source comments in English.** `docs/` may be Chinese.
- **Keep changes minimal.** No drive-by refactors, renames, or formatting
  churn outside the change's scope.
- **Dependencies are boundaries.** Do not add a dependency to `oc-dsl`
  outside its whitelist; do not add IO/async stacks to `oc-dsl` or
  `oc-format`. Declare IO deps in the capability crate that needs them.
- **When you change structure, update the docs.** Crate map, invariants,
  and `docs/design.md` move with the code in the same commit.
- Version single source of truth: `[workspace.package].version` in the
  root `Cargo.toml`; `tools/check-version-sync.sh` verifies propagation.
