#!/usr/bin/env bash
# check-dsl-deps.sh — enforce oc-dsl dependency whitelist (invariant 1).
#
# Rules:
#   1. `crates/oc-dsl/Cargo.toml` [dependencies] must only list
#      serde, serde_json, thiserror (and their feature flags).
#   2. `crates/oc-dsl/src/**` must not import std::fs, std::net, std::io,
#      tokio, async, reqwest, or any other IO/networking facility.
#
# This script parses the Cargo manifest and greps source code; it is a
# static-text check, not a full Rust lint. It will catch the obvious
# leaks but may miss indirect or macro-generated IO.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

DSL_CARGO="$REPO_ROOT/crates/oc-dsl/Cargo.toml"
DSL_SRC="$REPO_ROOT/crates/oc-dsl/src"

errors=0

# ── Rule 1: dependency whitelist ──────────────────────────────────────────

# Allowed direct dependency names (the crate name as it appears in Cargo.toml).
ALLOWED_DEPS="serde serde_json thiserror"

# Extract [dependencies] section lines that look like "name = ..." or "name = { ...".
# We parse from [dependencies] up to the next [...] section.
in_deps=false
while IFS= read -r line; do
    if [[ "$line" =~ ^\[dependencies\] ]]; then
        in_deps=true
        continue
    fi
    if [[ "$line" =~ ^\[ ]] && $in_deps; then
        in_deps=false
        continue
    fi
    if $in_deps; then
        # Skip comments and empty lines
        [[ "$line" =~ ^[[:space:]]*# ]] && continue
        [[ -z "${line// }" ]] && continue
        # Extract the dependency name (first token before "=" or "{")
        dep_name=$(echo "$line" | sed -n 's/^[[:space:]]*\([a-zA-Z0-9_-]*\).*/\1/p')
        if [[ -n "$dep_name" ]]; then
            if ! echo "$ALLOWED_DEPS" | grep -qw "$dep_name"; then
                echo "ERROR: oc-dsl has unlisted dependency: $dep_name (allowed: $ALLOWED_DEPS)"
                errors=$((errors + 1))
            fi
        fi
    fi
done < "$DSL_CARGO"

# ── Rule 2: no IO/async in source ─────────────────────────────────────────

# Patterns that indicate IO or async runtime usage.
# We check for `use std::fs`, `use std::net`, `use std::io`, `use std::process`,
# and for async-related keywords or crate references.
IO_PATTERNS=(
    'use std::fs::'
    'use std::net::'
    'use std::io::'
    'use std::process::'
    'use std::os::'
    '::fs::'
    '::net::'
    'std::io::'
    'std::fs::'
    'tokio::'
    'reqwest::'
    'async fn'
    'async {'
    '\.await'
)

if [[ -d "$DSL_SRC" ]]; then
    while IFS= read -r -d '' file; do
        for pattern in "${IO_PATTERNS[@]}"; do
            if grep -n "$pattern" "$file" 2>/dev/null; then
                echo "ERROR: $file contains IO/async pattern: $pattern"
                errors=$((errors + 1))
            fi
        done
    done < <(find "$DSL_SRC" -name '*.rs' -print0)
fi

if [[ $errors -gt 0 ]]; then
    echo "check-dsl-deps.sh: $errors violation(s) found"
    exit 1
fi

echo "check-dsl-deps.sh: OK"
exit 0