#!/usr/bin/env bash
# check-all.sh — run all boundary check scripts sequentially.
#
# Runs each check-*.sh script in order. Stops on the first failure.
# Output is readable and each script name is printed before execution.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

checks=(
    "check-dsl-deps.sh"
    "check-cli-thin.sh"
    "check-file-size.sh"
    "check-version-sync.sh"
    "check-typed-errors.sh"
)

passed=0
failed=0

for check in "${checks[@]}"; do
    echo "=== $check ==="
    if "$SCRIPT_DIR/$check"; then
        passed=$((passed + 1))
        echo ""
    else
        failed=$((failed + 1))
        echo "FAILED: $check"
        exit 1
    fi
done

echo "check-all.sh: all $passed check(s) passed"
exit 0