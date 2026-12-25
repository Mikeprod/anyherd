# ADR-0016: Move log and recovery of unfinished copies

- Status: Accepted
- Date: 2026-12-06 (log before write, as built); 2026-12-11 (recovery decided and built, question 11)
- Deciders: user (option a, "build the recovery"; 2026-12-11)
- Design sections: 7 (move log, failure handling)
- Milestones: [M5B](../ROADMAP.md#milestones)
- Open questions: 11
- Supersedes: none

## Context

A move makes many writes. If anyterm stops in the middle, the next run must know which
objects were copied, and must not copy one twice or lose track of one. A create returns
the new id only after it has happened, so a crash between the create and the record leaves
an object the log cannot name.

## Decision

- **Log file.** JSON lines at `$XDG_DATA_HOME/anyterm/moves/<timestamp>-<source>-to-<target>.jsonl`
  (`anyterm_move::log`; `~/.local/share` when `XDG_DATA_HOME` is unset). The file is
  created with `create_new`, so a move never reuses another move's log.
- **Records.** One per action, tagged by `kind`: `plan`, `copy_intent`, `copy`,
  `kept_link`, `link_rewrite`, `drop`, `reuse`, `verify`, `delete`. Each record is synced
  before its side effect, so a crash leaves a usable record.
- **Copies are two records.** `copy_intent` (old id, type, and the time `at` in seconds,
  UTC) is written before the create. `copy` (old id, new id) is written after it.
  `unfinished_copies` lists the old ids that have an intent and no `copy`.
- **Recovery,** run on the next start of a move that has unfinished copies, before any
  new copy:
  - Read the target's objects of the intent's type with the intent's name, `origin` `api`,
    and `created_date` at or after `at` less 300 seconds (`created_date` is read per
    candidate), and not already named by a `copy` record.
  - **One match:** write the `copy` record with its id, marked `adopted: true`. The match is
    by name and time, not proof.
  - **No match:** the create never happened. Write nothing, and copy the object again.
  - **Two or more matches:** stop with `AmbiguousRecovery`, and list their ids and names. The
    user chooses which is the copy, or deletes the others by hand.
  - An intent with no time (`at` 0, from a log written before this rule) stops the run with
    `Unfinished`.
- The rule does not use "the last created object": the API has no creation order, clocks can
  differ, and objects created in the app during the move would be picked up.
- Rollback, which would delete the new ids in `copy` records, is not built (ADR-0019).
- Reuse (ADR-0011) is logged as `reuse`, and a reused object is never deleted.

## Consequences

- A move that found unfinished copies cannot continue until recovery has run.
- The log holds ids only. The TUI log viewer resolves space names from the loaded spaces,
  and falls back to ids.

## Alternatives considered

- Refuse and stop, leaving the user to adopt or delete by hand. Not chosen: the rule above
  handles the one-match and no-match cases safely, and the question asked for it.

## Verification

- Unit: `crates/move/src/exec/tests/recover_tests.rs` (fakes).
- Live: `crates/move/tests/live_crash.rs` (ignored; all three cases passed against the
  scratch spaces on 2026-12-11).
