#!/usr/bin/env bash
# Runs the local checks from CLAUDE.md in order and stops at the first failure.
# Usage (from the repo root):
#   ./scripts/check.sh                      run every step
#   ./scripts/check.sh --list               print the step names, one per line
#   ./scripts/check.sh --only NAME          run only that step (repeatable)
#   ./scripts/check.sh --skip NAME          leave that step out (repeatable)
# Step names are the quoted names below and in scripts/check.ps1, which must match.
# Nothing is written except build output under target/.
# Python is taken from $PYTHON, or python3 when unset.

set -euo pipefail
SELF="$(cd "$(dirname "$0")" && pwd)/$(basename "$0")"
cd "$(dirname "$0")/.."
PYTHON="${PYTHON:-python3}"

LIST=0
ONLY=()
SKIP=()
RAN=0

usage() {
    sed -n '3,8p' "$SELF" | sed 's/^# \{0,1\}//'
}

# Parse the options. --list and the name checks read the step names from this script.
while [ "$#" -gt 0 ]; do
    case "$1" in
        --list) LIST=1 ;;
        --only | --skip)
            if [ "$#" -lt 2 ]; then
                echo "$1 needs a step name" >&2
                exit 2
            fi
            if [ "$1" = "--only" ]; then ONLY+=("$2"); else SKIP+=("$2"); fi
            shift
            ;;
        -h | --help)
            usage
            exit 0
            ;;
        *)
            echo "unknown option: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
    shift
done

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

# selected NAME: true when --only or --skip leaves this step in.
selected() {
    local name=$1 s
    if [ "${#ONLY[@]}" -gt 0 ]; then
        for s in "${ONLY[@]}"; do [ "$s" = "$name" ] && return 0; done
        return 1
    fi
    for s in "${SKIP[@]+"${SKIP[@]}"}"; do [ "$s" = "$name" ] && return 1; done
    return 0
}

# step NAME COMMAND...: lists, or runs, one step.
step() {
    local name=$1
    shift
    if [ "$LIST" -eq 1 ]; then
        echo "$name"
        return 0
    fi
    selected "$name" || return 0
    RAN=$((RAN + 1))
    run "$name" "$@"
}

# check_names NAME...: exits 2 on a name --list does not print. A misspelt name would
# otherwise run nothing, or everything, without a word.
check_names() {
    local name
    for name in "$@"; do
        if ! grep -Fxq -- "$name" <<< "$known"; then
            echo "unknown step: $name (see --list)" >&2
            exit 2
        fi
    done
}

if [ "$LIST" -eq 0 ]; then
    known=$(bash "$SELF" --list)
    if [ "${#ONLY[@]}" -gt 0 ]; then check_names "${ONLY[@]}"; fi
    if [ "${#SKIP[@]}" -gt 0 ]; then check_names "${SKIP[@]}"; fi
fi

step format cargo fmt --all --check

# Every lint in [workspace.lints] (Cargo.toml) is an error, in library, binary and test code.
# clippy.toml lets unit tests unwrap, expect and panic.
step clippy cargo clippy --workspace --all-targets -- -D warnings

step tests cargo test --workspace

step "probe tests" "$PYTHON" -I -m unittest discover -s scripts/tests -t . -p test_probe_anytype.py

step "module map tests" "$PYTHON" -I -m unittest discover -s scripts/tests -t . -p test_check_modules_map.py

step "module map" "$PYTHON" -I scripts/checks/check_modules_map.py

step "CLAUDE.md size tests" "$PYTHON" -I -m unittest discover -s scripts/tests -t . -p test_check_claude_md_size.py

step "CLAUDE.md size" "$PYTHON" -I scripts/checks/check_claude_md_size.py

step "agent sync tests" "$PYTHON" -I -m unittest discover -s scripts/tests -t . -p test_sync_agents.py

step "agent copies" "$PYTHON" -I scripts/agents/sync_agents.py --check

step "agent rules tests" "$PYTHON" -I -m unittest discover -s scripts/tests -t . -p test_check_agent_rules.py

step "agent rules" "$PYTHON" -I scripts/checks/check_agent_rules.py

step "check scripts match" "$PYTHON" -I -m unittest discover -s scripts/tests -t . -p test_check_scripts.py

step architecture "$PYTHON" -I scripts/checks/check_architecture.py

step "decision records" "$PYTHON" -I scripts/checks/check_adr.py

step "app version tests" "$PYTHON" -I -m unittest discover -s scripts/tests -t . -p test_check_app_version.py

step "app version" "$PYTHON" -I scripts/checks/check_app_version.py

step "doc links" "$PYTHON" -I scripts/checks/check_links.py

if [ "$LIST" -eq 1 ]; then
    exit 0
fi
if [ "$RAN" -eq 0 ]; then
    echo "no step selected" >&2
    exit 2
fi
echo "All checks passed."
