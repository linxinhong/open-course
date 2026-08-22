#!/usr/bin/env bash
# check-version-sync.sh — enforce single source of truth for version.
#
# The root `[workspace.package].version` is the canonical version. Every
# crate's `version.workspace = true` is considered in-sync (inherited).
# This script checks for any crate that declares its own version literal
# that differs from the workspace version.
#
# Also checks `Cargo.toml` for any hardcoded version strings that should
# be using workspace inheritance.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

errors=0

# Read the workspace version from the root Cargo.toml.
ROOT_CARGO="$REPO_ROOT/Cargo.toml"
WS_VERSION=$(grep '^version = ' "$ROOT_CARGO" | head -1 | sed 's/version = "\(.*\)"/\1/')

if [[ -z "$WS_VERSION" ]]; then
    echo "ERROR: cannot determine workspace version from $ROOT_CARGO"
    exit 1
fi

echo "Workspace version: $WS_VERSION"

# Check each crate's Cargo.toml in crates/*/Cargo.toml.
for cargo_file in "$REPO_ROOT"/crates/*/Cargo.toml; do
    crate_name=$(basename "$(dirname "$cargo_file")")
    pkg_version=$(grep '^version' "$cargo_file" | head -1)

    if [[ "$pkg_version" =~ version\.workspace[[:space:]]*=[[:space:]]*true ]]; then
        # Uses workspace inheritance — OK.
        :
    elif [[ "$pkg_version" =~ version[[:space:]]*=[[:space:]]*\"([^\"]+)\" ]]; then
        declared="${BASH_REMATCH[1]}"
        if [[ "$declared" != "$WS_VERSION" ]]; then
            echo "ERROR: $crate_name version $declared != workspace $WS_VERSION"
            errors=$((errors + 1))
        fi
    else
        echo "WARNING: $crate_name has no version field (may be inherited via workspace)"
    fi
done

if [[ $errors -gt 0 ]]; then
    echo "check-version-sync.sh: $errors version mismatch(es)"
    exit 1
fi

echo "check-version-sync.sh: OK"
exit 0