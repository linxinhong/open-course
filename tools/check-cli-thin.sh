#!/usr/bin/env bash
# check-cli-thin.sh — enforce oc-cli thin-shell invariant (invariant 6).
#
# Rules:
#   1. `oc-cli` must only directly depend on `oc-mcp` (no other workspace
#      crates, no business-logic dependencies).
#   2. `oc-cli/src/main.rs` must not exceed 800 lines.
#   3. `oc-cli` source must not import business-logic types from capability
#      crates (oc-generate, oc-play, oc-analytics, oc-export, oc-dsl, oc-format).
#
# This is a static-text check; it does not parse Rust ASTs.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

CLI_CARGO="$REPO_ROOT/crates/oc-cli/Cargo.toml"
CLI_SRC="$REPO_ROOT/crates/oc-cli/src"

errors=0

# ── Rule 1: dependency check ──────────────────────────────────────────────

# Allowed workspace dependencies for oc-cli.
ALLOWED_WORKSPACE_DEPS="oc-mcp"

# Allowed external deps for oc-cli (CLI argument parsing, etc.).
# We don't enumerate all; we check that no OTHER workspace crate is listed.
WORKSPACE_CRATES=(
    "oc-dsl" "oc-format" "oc-generate" "oc-play"
    "oc-analytics" "oc-export" "oc-mcp"
)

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
        [[ "$line" =~ ^[[:space:]]*# ]] && continue
        [[ -z "${line// }" ]] && continue
        for crate in "${WORKSPACE_CRATES[@]}"; do
            if [[ "$line" =~ ^[[:space:]]*$crate[[:space:]]*= ]]; then
                if [[ "$crate" != "oc-mcp" ]]; then
                    echo "ERROR: oc-cli depends on $crate (only oc-mcp allowed)"
                    errors=$((errors + 1))
                fi
            fi
        done
    fi
done < "$CLI_CARGO"

# ── Rule 2: source line count ─────────────────────────────────────────────

if [[ -d "$CLI_SRC" ]]; then
    while IFS= read -r -d '' file; do
        lines=$(wc -l < "$file")
        if [[ $lines -gt 800 ]]; then
            echo "ERROR: $file has $lines lines (max 800)"
            errors=$((errors + 1))
        fi
    done < <(find "$CLI_SRC" -name '*.rs' -print0)
fi

# ── Rule 3: no business-logic imports ─────────────────────────────────────

# Capability crate names that should NOT appear in oc-cli source.
CAPABILITY_CRATES=(
    "oc_dsl" "oc_format" "oc_generate" "oc_play"
    "oc_analytics" "oc_export"
)

if [[ -d "$CLI_SRC" ]]; then
    while IFS= read -r -d '' file; do
        for crate in "${CAPABILITY_CRATES[@]}"; do
            if grep -n "use $crate::" "$file" 2>/dev/null; then
                echo "ERROR: $file imports from $crate (business logic in CLI)"
                errors=$((errors + 1))
            fi
            if grep -n "extern crate $crate" "$file" 2>/dev/null; then
                echo "ERROR: $file declares extern crate $crate (business logic in CLI)"
                errors=$((errors + 1))
            fi
        done
    done < <(find "$CLI_SRC" -name '*.rs' -print0)
fi

if [[ $errors -gt 0 ]]; then
    echo "check-cli-thin.sh: $errors violation(s) found"
    exit 1
fi

echo "check-cli-thin.sh: OK"
exit 0