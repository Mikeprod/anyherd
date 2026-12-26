#!/usr/bin/env bash
# Runs the local checks from CLAUDE.md in order and stops at the first failure.
# Usage (from the repo root):  ./scripts/check.sh
# Nothing is written except build output under target/.
# Python is taken from $PYTHON, or python3 when unset.

set -euo pipefail
cd "$(dirname "$0")/.."
PYTHON="${PYTHON:-python3}"

# run NAME COMMAND...: prints a heading, runs the command, stops on failure.
run() {
    local name=$1
    shift
    echo "== $name"
    local status=0
    "$@" || status=$?
    if [ "$status" -ne 0 ]; then
        echo "FAILED: $name (exit $status)" >&2
        exit "$status"
    fi
}

run format cargo fmt --all --check

# Every lint in [workspace.lints] (Cargo.toml) is an error, in library, binary and test code.
# clippy.toml lets unit tests unwrap, expect and panic.
run clippy cargo clippy --workspace --all-targets -- -D warnings

run tests cargo test --workspace

run "probe tests" "$PYTHON" -I scripts/tests/test_probe_anytype.py

run "module map" "$PYTHON" -I scripts/checks/check_modules_map.py

run "agent sync tests" "$PYTHON" -I scripts/tests/test_sync_agents.py

run "agent copies" "$PYTHON" -I scripts/agents/sync_agents.py --check

run architecture "$PYTHON" -I scripts/checks/check_architecture.py

run "decision records" "$PYTHON" -I scripts/checks/check_adr.py

run "app version tests" "$PYTHON" -I scripts/tests/test_check_app_version.py

run "app version" "$PYTHON" -I scripts/checks/check_app_version.py

run "user doc links" "$PYTHON" -I scripts/checks/check_links.py

echo "All checks passed."
