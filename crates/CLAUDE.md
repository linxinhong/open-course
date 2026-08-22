# crates/CLAUDE.md

Thin navigation layer for the workspace crates. See `AGENTS.md` for the
canonical rules, commands, invariants, and working agreements. See
`docs/design.md` for the full architecture decision record.

## Crate map

| Crate | Layer | Responsibility |
| --- | --- | --- |
| `oc-dsl` | contract | Course DSL types + validate/normalize/migrate. No IO, no async. |
| `oc-format` | format | `.cr` ZIP container I/O, manifest, runtime JSONL. Raw-preserving writes. |
| `oc-generate` | capability | LLM provider trait, prompt templates, generation state machine. |
| `oc-play` | capability | Action playback state machine + tutor context assembly. |
| `oc-analytics` | capability | Learning-behavior analytics over runtime JSONL. |
| `oc-export` | capability | Self-contained HTML and OOXML pptx export. |
| `oc-mcp` | agent interface | MCP wire + tool registry. The logic center. |
| `oc-cli` | agent interface | Thin-shell binary `opencourse`. No business logic. |

Dependency arrows point downward only; capability crates never depend on
each other — `oc-mcp` composes them.

## Key invariants

1. `oc-dsl` stays IO-free and async-free; dependency whitelist:
   serde/serde_json/thiserror — enforced by `tools/check-dsl-deps.sh`.
2. Write tools take `&self`, validate, and return a command.
3. `.cr` writes are raw-preserving: unknown fields survive round-trip.
4. Newer format version documents are rejected, never silently downgraded.
5. Typed error enums everywhere (`thiserror`); `Result<_, String>` forbidden.
6. `oc-cli` contains no business logic — enforced by `tools/check-cli-thin.sh`.
7. No `.rs` file exceeds 800 lines — enforced by `tools/check-file-size.sh`.
8. Runtime learning records are append-only; carry `sceneId` + `contentRev`.

## Adding a new crate

1. Create `crates/<name>/Cargo.toml` with `version.workspace = true`.
2. Add `crates/<name>/src/lib.rs` (or `main.rs` for binaries).
3. `cargo build -p <name>` — the workspace glob `members = ["crates/*"]` picks
   it up automatically.
4. Update this crate map and `AGENTS.md` in the same commit.

## Adding a dependency

- `oc-dsl`: only serde/serde_json/thiserror. Never add IO/async deps.
- `oc-format`: may use `std::io`, ZIP, JSON deps. No async/network runtime.
- Capability crates (`oc-generate`, `oc-play`, etc.): may pull async/network
  deps as needed.
- Never add a workspace-level dependency in the root `Cargo.toml` — each crate
  declares its own.

## Before committing

```bash
cargo fmt --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace -- -D warnings
tools/check-all.sh
```