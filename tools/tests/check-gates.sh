#!/usr/bin/env bash
# Exercise each boundary gate against a disposable miniature workspace.
# The real checkout is never changed: all fixtures live under mktemp.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
TMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/open-course-gates.XXXXXX")"
trap 'rm -rf "$TMP_ROOT"' EXIT

WORKSPACE="$TMP_ROOT/repo"
mkdir -p "$WORKSPACE/tools" "$WORKSPACE/crates/oc-dsl/src" "$WORKSPACE/crates/oc-cli/src"
cp "$REPO_ROOT"/tools/check-{dsl-deps,cli-thin,file-size,version-sync,typed-errors}.sh \
    "$WORKSPACE/tools/"

expect_failure() {
    if "$@" >/dev/null 2>&1; then
        echo "ERROR: expected failure: $*" >&2
        exit 1
    fi
}

write_base_manifests() {
    printf '[workspace.package]\nversion = "0.1.0"\n' > "$WORKSPACE/Cargo.toml"
    printf '[package]\nname = "oc-dsl"\nversion.workspace = true\n[dependencies]\nserde = "1"\n' \
        > "$WORKSPACE/crates/oc-dsl/Cargo.toml"
    printf '[package]\nname = "oc-cli"\nversion.workspace = true\n[dependencies]\noc-mcp = "1"\n' \
        > "$WORKSPACE/crates/oc-cli/Cargo.toml"
    printf 'pub fn ok() {}\n' > "$WORKSPACE/crates/oc-dsl/src/lib.rs"
    printf 'fn main() {}\n' > "$WORKSPACE/crates/oc-cli/src/main.rs"
}

write_base_manifests
printf 'tokio = "1"\n' >> "$WORKSPACE/crates/oc-dsl/Cargo.toml"
expect_failure "$WORKSPACE/tools/check-dsl-deps.sh"

write_base_manifests
printf 'use std::fs::File;\n' >> "$WORKSPACE/crates/oc-dsl/src/lib.rs"
expect_failure "$WORKSPACE/tools/check-dsl-deps.sh"

write_base_manifests
printf 'oc-dsl = "1"\n' >> "$WORKSPACE/crates/oc-cli/Cargo.toml"
expect_failure "$WORKSPACE/tools/check-cli-thin.sh"

write_base_manifests
printf 'use oc_generate::Plan;\n' >> "$WORKSPACE/crates/oc-cli/src/main.rs"
expect_failure "$WORKSPACE/tools/check-cli-thin.sh"

write_base_manifests
for _ in $(seq 1 801); do
    printf '//\n' >> "$WORKSPACE/crates/oc-dsl/src/too_long.rs"
done
expect_failure "$WORKSPACE/tools/check-file-size.sh"

write_base_manifests
printf '[package]\nname = "oc-format"\nversion = "9.9.9"\n' > "$WORKSPACE/crates/oc-format.Cargo.toml"
mkdir -p "$WORKSPACE/crates/oc-format"
mv "$WORKSPACE/crates/oc-format.Cargo.toml" "$WORKSPACE/crates/oc-format/Cargo.toml"
expect_failure "$WORKSPACE/tools/check-version-sync.sh"

write_base_manifests
printf 'pub fn bad() -> Result<(), String> { Ok(()) }\n' > "$WORKSPACE/crates/oc-dsl/src/typed.rs"
expect_failure "$WORKSPACE/tools/check-typed-errors.sh"

echo "check-gates.sh: all negative gate checks passed"
