#!/usr/bin/env bash
# Measures line coverage for the workspace with cargo-llvm-cov.
#
# Writes into target/coverage/:
#   summary.json  totals and per-file line coverage (cargo llvm-cov JSON)
#   html/         browsable report (open html/index.html)
#   badge.json    shields.io endpoint data for a coverage badge
#
# Usage (from the repo root):  ./scripts/coverage.sh [--no-html]
# Needs: cargo binstall -y cargo-llvm-cov (or cargo install cargo-llvm-cov --locked), and rustup component add llvm-tools-preview.
# Live integration tests are #[ignore] and are not part of the measurement.
# Test-only files (tests/ folders, *_tests.rs, live_tests/) are excluded, so the
# figure reflects production code. Live helpers would otherwise count as 0%.
# Python is taken from $PYTHON, or python3 when unset.

set -euo pipefail
cd "$(dirname "$0")/.."
PYTHON="${PYTHON:-python3}"

no_html=0
case "${1:-}" in
    "") ;;
    --no-html) no_html=1 ;;
    *)
        echo "Usage: $0 [--no-html]" >&2
        exit 2
        ;;
esac

out="target/coverage"
mkdir -p "$out"

if ! command -v cargo-llvm-cov > /dev/null 2>&1; then
    echo "cargo-llvm-cov is not installed. Run: cargo binstall -y cargo-llvm-cov (or: cargo install cargo-llvm-cov --locked)" >&2
    exit 1
fi

# Accepts both / and \ because Windows paths use backslashes.
ignore='([/\\]tests?[/\\]|_tests\.rs$|live_tests[/\\]|[/\\]tests\.rs$)'

# Run the tests once and record coverage; the report commands reuse that data.
cargo llvm-cov --workspace --ignore-filename-regex "$ignore" --json --output-path "$out/summary.json"

if [ "$no_html" -eq 0 ]; then
    cargo llvm-cov report --html --ignore-filename-regex "$ignore" --output-dir "$out"
fi

# Reads the totals, writes badge.json and prints the two result lines.
# Colour bands follow the usual shields.io coverage scale.
"$PYTHON" -I - "$out" "$no_html" << 'PY'
import json
import math
import os
import sys

out, no_html = sys.argv[1], sys.argv[2] == "1"
with open(os.path.join(out, "summary.json"), encoding="utf-8") as handle:
    lines = json.load(handle)["data"][0]["totals"]["lines"]

percent = math.floor(lines["percent"])
if percent >= 90:
    color = "brightgreen"
elif percent >= 80:
    color = "green"
elif percent >= 70:
    color = "yellowgreen"
elif percent >= 60:
    color = "yellow"
else:
    color = "red"

badge = {"schemaVersion": 1, "label": "coverage", "message": f"{percent}%", "color": color}
badge_path = os.path.join(out, "badge.json")
with open(badge_path, "w", encoding="utf-8") as handle:
    json.dump(badge, handle, indent=2)
    handle.write("\n")

print(f"Line coverage: {lines['percent']:.2f}% ({lines['covered']} of {lines['count']} lines)")
print(f"Badge data: {badge_path} ({percent}%, {color})")
if not no_html:
    print(f"HTML report: {os.path.join(out, 'html', 'index.html')}")
PY
