#!/usr/bin/env bash
# check-file-size.sh — enforce 800-line limit on all .rs files (invariant 7).
#
# Scans all working-tree Rust source files in the workspace. This includes
# untracked files so a local pre-commit run cannot report a false pass while
# new implementation is still unstaged. Errors list the path and line count.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

MAX_LINES=800
errors=0

cd "$REPO_ROOT"

file_list=$(find crates -type f -name '*.rs' -print)

while IFS= read -r file; do
    [[ -z "$file" ]] && continue
    if [[ -f "$file" ]]; then
        lines=$(wc -l < "$file")
        if [[ $lines -gt $MAX_LINES ]]; then
            echo "ERROR: $file has $lines lines (max $MAX_LINES)"
            errors=$((errors + 1))
        fi
    fi
done <<< "$file_list"

if [[ $errors -gt 0 ]]; then
    echo "check-file-size.sh: $errors file(s) exceed $MAX_LINES lines"
    exit 1
fi

echo "check-file-size.sh: OK (no file exceeds $MAX_LINES lines)"
exit 0
