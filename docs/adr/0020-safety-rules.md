# ADR-0020: Safety rules for bulk actions

- Status: Accepted
- Date: 2026-12-06 (test space rule, from section 8); 2026-12-12 (typed count on the command line); 2026-12-21 (an unset `ANYTERM_TEST_SPACE` skips the live test, and the skip is printed)
- Deciders: user
- Design sections: 7 (step 4), 8
- Open questions: 6
- Supersedes: none

## Context

anyterm can change many objects in an Anytype space in one action. A mistake is hard to
undo, and the API key gives full access to the instance.

## Decision

- **Dry run is the default** for every bulk action. Showing the plan is not optional, and
  there is no path that skips the plan.
- **No move or delete without a typed confirmation.** In the TUI this is the typed count of
  objects. On the command line it is `--confirm N`.
- **Source deletion requires a passing verify** in the same run. This covers the archive and
  the permanent delete alike (ADR-0018, ADR-0019).
- **A permanent move delete is never the default.** It is offered on the copy screen as `P`
  and on the command line as `--permanent`.
- **Backups are always taken** before a move and before a permanent delete (ADR-0017).
- **The API key is never logged.** It is read from `ANYTERM_API_KEY` or a key file, and is
  redacted in `tracing` output. The pairing flow never prints it.
- **Integration tests touch only the scratch space** named in `ANYTERM_TEST_SPACE`. A test
  without that variable is skipped, not run against a default space. The skip prints a
  `SKIPPED, not set:` line to stderr, so it shows in the run output. A variable that names a
  space which does not exist is not a skip: the test fails with the API's error. CI never
  runs them (ADR-0022).
- **The executor checks the source-deletion gate in code**, not only in the UI.

## Consequences

- A new bulk action must have a dry run and a typed count, or it does not ship.
- Tests that need a space must read `ANYTERM_TEST_SPACE` and nothing else.

## Alternatives considered

- Confirmation in the UI only. Rejected: the executor must refuse on its own.

## Verification

- Executor tests for the gate in `crates/move/src/exec/tests/`.
- Live tests check `ANYTERM_TEST_SPACE`, and the live-test skip rule in `docs/LIVE-TESTS.md`.
