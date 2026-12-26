# roadmap-challenger

Challenges the roadmap, the GitHub milestones and the open issues. Its prompt is in [agent.md](agent.md).

## Use when

Before planning a release, or when a roadmap item is added or changed.

## Inputs

- `docs/ROADMAP.md`, the last entry of `docs/STATUS-LOG.md`, and the sections of `docs/DESIGN.md` that each open item cites.
- The GitHub state, from `python -I scripts/roadmap/roadmap_sync.py` (dry run) and read-only `gh issue` commands.
- `docs/adr/README.md`, when an item cites a decision.

## Process

Checks each open item for dependencies, unanswered questions, unverified API assumptions, live-test scope, scope and safety gaps, and milestone fit. Every finding cites its evidence.

## Output

`output/<date>.md` in this folder: a summary, a findings table, questions for the owner, and what was not checked. The folder holds its own `.gitignore`, so its files are not committed. The agent writes nothing else.

## Check

Each finding names a file and line or an issue number. The agent never runs `--apply`, never changes GitHub, and never edits the roadmap. The owner decides what to act on.
