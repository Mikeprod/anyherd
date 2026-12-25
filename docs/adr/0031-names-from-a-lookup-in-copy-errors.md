# ADR-0031: Copy and move errors name objects from a lookup

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 2, 7
- Milestones: [M7](../ROADMAP.md#milestones)
- Supersedes: none (narrows the "structured backend errors" item in ADR-0024)

## Context

ADR-0024 says a user-facing error names an object, not its id. Until now the copy run
built its messages from `ExecError`, and then replaced ids with names in the finished text
(`name_ids`). That missed any id it did not see in the sources, so the errors before the
run (the source reads and the backup) and some fallback messages still showed ids. ADR-0024
asked for structured backend errors to fix this. Backend errors reach the UI as text, but
none of them names an object, so typing them does not name anything.

## Decision

- The copy screen builds a lookup of names when it opens: `ObjectNames`
  (`crates/tui/src/copy_flow/screen.rs`), from the review's rows. An object with no name
  takes its label from the body, as the review shows it. An empty name means the object has
  none.
- The lookup goes with the duplicate check (`Cmd::FindDuplicates`) and the run
  (`Cmd::RunCopy`). The command line builds the same lookup from its dry run's move lines.
- Every message about a copy is made from the lookup, not by replacing text:
  - `exec_text` (`crates/tui/src/runtime/copy_run.rs`) covers every `ExecError` variant. It
    is written without a catch-all arm, so a new variant must say how it is shown.
  - `read_failure_text` names the object of a read failure.
  - `backup_text` names the object of a backup failure and keeps the backup's path.
  - `check_failure` uses the same text for the duplicate and template checks.
- `name_ids` is removed.
- An id that is not in the lookup is described as "an object outside the move". The move log
  keeps the ids.
- Backend errors stay text. They name no object, so the UI does not need them typed.

## Consequences

- No error text in a copy or move shows an object's id, for an object in the lookup. A test
  (`no_copy_error_shows_the_id_of_a_named_object`) checks this for every variant that carries
  an id.
- The copy screen and the command line name the same objects.
- A copy error can still show an id for an object that is not in the review's rows. Such an
  object is described as outside the move, not named by id.
- The list of names is built once per copy, so a copy of a very large review holds one name
  per object.

## Alternatives considered

- Keep `name_ids`, and add ids to it. Rejected: text replacement misses ids it was not given,
  and it changes a message's wording silently.
- Type every `BackendError` for the UI. Rejected for now: the load errors name no object, so
  the typed errors would only move text around.

## Verification

- `crates/tui/src/runtime/copy_run.rs`, `name_tests`: one test per variant family, plus
  `no_copy_error_shows_the_id_of_a_named_object` and the backup and planner cases.
- `crates/tui/src/copy_flow/tests/flow_tests.rs`: `the_copy_screen_carries_the_names_its_run_will_use`.
- Not run live. The copy and move live tests in `crates/tui/src/runtime/live_tests/` pass an
  empty lookup, so they check the path, not the names.

## History

- 2026-12-20: decided. Replaces the `name_ids` approach of ADR-0024 and closes the
  "structured backend errors" row of the V1 list.
