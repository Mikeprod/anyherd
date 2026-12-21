#!/usr/bin/env bash
# Records the three demo clips in this order, from the repository root:
#   1. cli.tape   read-only: list and a dry run
#   2. tui.tape   read-only: browse, filter, select, review, cancel
#   3. move.tape  WRITES to the scratch spaces: a full move
# Stops at the first failed recording. Needs VHS and ttyd on PATH, and a debug build
# (cargo build -p anyterm). The move clip archives the demo tasks, so clean up afterwards.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
for tape in cli tui move; do
    echo "recording docs/media/$tape.tape"
    vhs "docs/media/$tape.tape"
done
