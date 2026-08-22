# open-course

`open-course` is a Rust course-authoring tool that turns a topic into a
single `.cr` classroom file. It is designed for agent-driven preparation,
teaching, and tutoring: the MCP layer owns course operations, while the CLI is
a thin shell over the same logic.

## Status

M0 is complete. M1 provides a provider boundary, deterministic generation
pipeline, and course command layer. The CLI exposes the M1 command surface;
release verification is tracked in `docs/observe/tasks/`.

## Build and test

```bash
cargo build
cargo test --workspace
cargo clippy --workspace -- -D warnings
cargo fmt --check
cargo deny check
```

## CLI

```text
opencourse create <topic> -o <file.cr> [--force]
opencourse outline <file.cr>
opencourse scene regen <file.cr> <scene-id>
```

For generation commands, set the OpenAI-compatible provider configuration:

```text
OPENCOURSE_PROVIDER_ENDPOINT
OPENCOURSE_PROVIDER_MODEL
OPENCOURSE_PROVIDER_API_KEY
```

The CLI never prints the API key. Existing targets are refused by default;
`--force` writes a temporary sibling file and then atomically replaces the
target.

## Repository guide

- `crates/oc-dsl`: IO-free course contract and validation.
- `crates/oc-format`: raw-preserving `.cr` ZIP container and runtime log.
- `crates/oc-generate`: provider adapter and generation pipeline.
- `crates/oc-mcp`: transport-free course commands.
- `crates/oc-cli`: command-line thin shell.

Read `AGENTS.md`, `docs/design.md`, and `docs/observe/current-state.md` before
making non-trivial changes.
