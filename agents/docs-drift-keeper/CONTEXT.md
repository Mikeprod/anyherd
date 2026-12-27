# docs-drift-keeper

Keeps the module map and the live-test list in step with the code. Its prompt is in [agent.md](agent.md).

## Use when

A module or a live test file was added, moved or removed.

## Inputs

- The module maps (`docs/MODULES.md` and each crate's `MODULES.md`) and `docs/LIVE-TESTS.md`.
- The source tree and the live test files.

## Process

Updates the two docs to match the code. Runs `python -I scripts/checks/check_modules_map.py` until it passes.

## Output

Edits to the module maps and `docs/LIVE-TESTS.md` only.

## Check

`python -I scripts/checks/check_modules_map.py` passes. It never changes a design decision.
