#!/usr/bin/env bash
# check-typed-errors.sh — prevent Result<_, String> in Rust source (invariant 5).
#
# This is a static-text check, not a full Rust lint. It greps for the
# pattern `Result<_, String>` (or `Result<..., String>`) in version-controlled
# .rs files. It does NOT catch:
#   - type aliases that resolve to String
#   - macro-generated code
#   - String used indirectly through a type parameter
#
# False positives are possible if `String` appears inside a Result where the
# error type is not literally `String` (e.g. `Result<_, MyError<String>>`).
# The check uses word-boundary matching to reduce false positives.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

errors=0

cd "$REPO_ROOT"

if git rev-parse --git-dir >/dev/null 2>&1; then
    file_list=$(git ls-files '*.rs')
else
    file_list=$(find . -name '*.rs' -type f)
fi

while IFS= read -r file; do
    [[ -z "$file" ]] && continue
    if [[ -f "$file" ]]; then
        # Match Result<_, String> or Result<..., String> patterns.
        # We look for `String` as the second type parameter of Result.
        if grep -n 'Result<[^>]*,[[:space:]]*String[[:space:]]*>' "$file" 2>/dev/null; then
            echo "ERROR: $file contains Result<_, String> (use typed error enum)"
            errors=$((errors + 1))
        fi
        # Also catch the simple form: Result<_, String>
        if grep -n 'Result<_,[[:space:]]*String[[:space:]]*>' "$file" 2>/dev/null; then
            echo "ERROR: $file contains Result<_, String> (use typed error enum)"
            errors=$((errors + 1))
        fi
    fi
done <<< "$file_list"

if [[ $errors -gt 0 ]]; then
    echo "check-typed-errors.sh: $errors violation(s) found"
    echo "Note: this is a static-text check. False positives are possible."
    exit 1
fi

echo "check-typed-errors.sh: OK"
exit 0