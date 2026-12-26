# user-docs-checker

Verifies the user docs against the code: keys, CLI flags, config keys, messages and paths. Its prompt is in [agent.md](agent.md).

## Use when

A feature is done and its tests pass.

## Inputs

- `docs/user/` and `README.md`.
- The code they describe.
- `docs/ROADMAP.md` (Verification debt).

## Process

Checks each claim in the user docs against the code and the roadmap's manual-check status. Runs `git` read commands and `scripts/checks/check_links.py`.

## Output

A final message listing each claim that does not match the code.

## Check

Read-only. It never edits a file.
