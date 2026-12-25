# ADR-0019: Source deletion as the move action; failure handling

- Status: Accepted
- Date: 2026-12-07 (failure handling and the report); 2026-12-11 (the move action, no flag); 2026-12-12 (the three choices, `P` and `--permanent`)
- Deciders: user
- Design sections: 5 (log viewer), 7 (steps 6 and 9), 8
- Milestones: [M6](../ROADMAP.md#milestones)
- Open questions: 7
- Supersedes: `--allow-delete` (2026-12-11), and the rollback hint in the report (2026-12-07)

## Context

A move is only useful if the originals can go. Deleting them is the most dangerous
action in the product, so the gate and the choices must be explicit, and a failure must
never delete a source.

## Decision

- **Choices.** The copy screen offers three actions, each with the same typed count:
  - `m` move: the originals are archived into the source Bin after verify. This is the
    default move.
  - `P` move and delete for good: the originals are deleted permanently after verify, with
    no Bin to restore from. Never the default.
  - `k` copy: the originals stay.
  - Enter does nothing until one is chosen. The TUI needs no flag to delete.
  - The command line has the same choices: `--permanent` for `P`, and no flag for `m`.
- **Gate.** Source deletion runs only after `run_confirmed` returns Ok, which means verify
  passed (ADR-0018). Deletion is in reverse dependency order: queries and collections first,
  then objects, then templates and types.
- **Kept originals.** A moved original that an object outside the move still links to is
  not deleted. It stays in the source and is listed in the report as kept. The check reads
  the links of every source object, property links, body links and mentions included,
  because a backlink read cannot find them (API-NOTES, "Links, live").
- **Log first.** Each delete is logged before its call, with `permanent: true` for `P`.
- **Failure.** A failed step stops the run, keeps the source objects, and shows the log.
  Sources are never deleted after a failed verify. Each step is idempotent: a re-run skips
  objects already in the log as copied.
- **Report.** The report says success, or the first failure, with the path to the log. It
  has no rollback hint. Undoing a move is planned ([issue 55](https://github.com/Mikeprod/anyherd/issues/55)): delete the copies
  listed in the log.
- Rollback deletes the created copies, adopted ones included (ADR-0016).

## Consequences

- A source is deleted only in the run the user confirmed, after a passing verify.
- A failed run can leave copies in the target and originals in the source. The log says
  which.

## Alternatives considered

- A `--allow-delete` flag in the TUI. Removed on 2026-12-11: the choice on the copy screen
  is the gate.
- A rollback hint in the report. Dropped on 2026-12-07: rollback was not built, and the
  promise could not be kept.

## Verification

- `crates/move/src/exec/tests/delete_tests.rs`; live: `crates/move/tests/live_delete.rs`
  (written, not run as of 2026-12-12).
