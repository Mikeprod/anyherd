# ADR-0006: Command-line move

- Status: Accepted
- Date: 2026-12-11 (dry run), 2026-12-12 (run), 2026-12-19 (ids file)
- Deciders: user
- Design sections: 5 (command line), 8
- Supersedes: none

## Context

A move creates objects in the target. CLAUDE.md rule 3 says a move's dry run must
be runnable on the command line as well as in the TUI. The command line also needs
to run a move, with the same safety as the TUI.

## Decision

- `anyterm move --from <space> --to <space> <object-id>... --dry-run` prints the plan
  and writes nothing. `--from` and `--to` take a space's name or id.
- The plan is the one the review gives when every dependency is accepted as Move,
  which is the default suggestion and the only plan the command can run. The two
  decisions the setup makes without asking are made the same way on the command
  line: a mention that no space can read is a Reference, and a mention or body
  link that no space can read, or that was deleted for good, is a Drop (ADR-0009).
- The output lists: the objects that would move, each with its reason; the objects
  already in the target; the objects left out because they are in the Bin; the links
  dropped; the moved objects that would duplicate an object in the target; and the
  types and properties step 0 would create in the target.
- The dry run reads the source and the target. It creates nothing and never calls a
  write route.
- Without `--dry-run` the command runs the move. It needs `--confirm N`, where N is
  the number of objects the plan moves, the same typed count as the TUI. Without a
  matching N it writes nothing and says how many objects it would move.
- `--permanent` deletes the originals for good instead of archiving them into the
  source Bin (ADR-0019). The backup is still taken first.
- Object ids can come from a file with `--ids-file <path>`, or from stdin with
  `--ids-file -`. A line is an id, or a row of `anyterm list` output (space, id,
  name). Rows of another space are skipped and counted in the dry run, so
  `anyterm list --filter ... | anyterm move ... --ids-file - --dry-run` works. Each id
  is moved once. Lines starting with `#` are comments. The ids-file option does not
  change the dry-run default or the `--confirm` count.
- The command refuses what it cannot answer: moved objects that would duplicate an
  object in the target, and types the target must create. Those moves run from the
  TUI, which asks.
- A run uses the TUI's own path, so its backup, log and verify are the same. Its
  output lists the moved objects, what happened to the originals, the move log path
  and the backup path.

## Consequences

- The command line and the TUI share the planner and the executor. A change to the
  move changes both.
- The command line cannot answer questions. Anything that needs a question is
  refused with a message that says to use the TUI.

## Alternatives considered

- A command line with every TUI decision. Not needed: decisions for References and
  drops are made in the TUI.

## Verification

- `bin/anyterm/src/move_cmd/tests.rs`; the live test `bin/anyterm/tests/live_cli.rs`
  (ignored).
