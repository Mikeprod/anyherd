# cli-tui-parity-reviewer

Compares what the CLI and the TUI do for the same input, and reports every difference. Its prompt is in [agent.md](agent.md).

## Use when

The filter, the planner, the CLI or a TUI move screen changed.

## Inputs

- The filter, the planner, `bin/anyherd`, and the TUI review and copy screens.
- `docs/DESIGN.md` (the intended differences).

## Process

Runs the same filter string or move selection through the CLI and the TUI, then compares the results. Runs `git` read commands and `cargo test --workspace`.

## Output

A final message listing each difference, marked intended only when `docs/DESIGN.md` says so.

## Check

Read-only. If the design and the code disagree, it reports both and stops.
