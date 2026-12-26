# safety-rules-reviewer

Checks a branch's changes against the seven hard rules in `CLAUDE.md`. Its prompt is in [agent.md](agent.md).

## Use when

Before each commit, and before a pull request.

## Inputs

- The branch diff (`git diff main...HEAD` and the working tree).
- `CLAUDE.md` (Hard rules).
- The safety section of `docs/DESIGN.md`.

## Process

Reads the diff, then checks each hard rule against it. Runs `scripts/checks/check_architecture.py`.

## Output

A final message listing each violation with its file and line, or saying that none applies.

## Check

It is advice. It never edits a file. The author decides what to fix.
