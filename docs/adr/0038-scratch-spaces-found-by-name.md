# ADR-0038: Live-test scratch spaces are found by name, and one probe checks Anytype first

- Status: Accepted
- Date: 2026-12-21
- Deciders: user
- Design sections: 10 (the live-test setup is part of the test tooling)
- Supersedes: none. Does not change ADR-0020 (see Context)

## Context

The live tests write to two scratch spaces. Until now the scripts hardcoded their
ids and names (the maintainer's two spaces, by id and name), and the live
test constants repeated the names. A developer who makes their own scratch spaces
had to edit four scripts, the Rust tests and the doc. The only check that Anytype
was up was an inline request in each shell wrapper, with no timeout, and it gave
one message for every failure.

Hard rule 1 (CLAUDE.md) requires that tests touch only the space named in
`ANYTERM_TEST_SPACE`. The id check was the gate that enforced it.

ADR-0020 says a live test without `ANYTERM_TEST_SPACE` is skipped. Until 2026-12-21 the
code failed such a test instead. That was fixed on 2026-12-21 (ADR-0020, History of this
record below), so the skip and this record now agree.

## Decision

- The two scratch spaces are found by name, and the scripts and tests write no space id. The names default to `anyterm-test-source` and `anyterm-test-target` (superseded by ADR-0041: now `anyherd-test-source` and `anyherd-test-target`)
  and can be changed with `ANYTERM_TEST_SPACE_NAME` and `ANYTERM_TARGET_SPACE_NAME`.
- `scripts/probe_anytype.py` is the one check. It reads only. In order, it checks
  that the key is present, that Anytype answers at `ANYTERM_URL` within a timeout
  (with retries on connection errors), that the key is accepted, and that each
  scratch name matches exactly one space. It also refuses when the two resolve to
  the same space. Each failure prints one message that says what to do.
- The shell wrappers (`live-env`) and the fixture and clear scripts run the probe
  and use the ids it prints. The fixture and clear scripts refuse a
  `ANYTERM_TEST_SPACE` that the probe does not find by that name.
- The Rust live tests read the two names from the environment, with the same
  defaults.

## Consequences

- A developer creates two empty spaces and runs the same commands as anyone else.
  No file in the repository needs editing.
- A name is a weaker gate than an id. A space that a developer names as a scratch
  space is a scratch space for the tests. The docs say to use spaces with no content
  that matters.
- The probe is covered by `scripts/tests/test_probe_anytype.py`, which runs in
  `scripts/check.sh` and `scripts/check.ps1` against a stub server, so no Anytype is
  needed.
- The maintainer's existing spaces, named "scratch term" and "Target scratch", work
  by setting the two `*_NAME` variables to those names. Nothing else changes.
- Dated live-run results moved to `docs/API-NOTES.md`, "Live test runs (history)".

## Alternatives considered

- **Keep the ids and add a config file.** Rejected: each developer still edits a
  file in the repository, and the ids are still hard to read.
- **Keep the ids in the environment.** Rejected: an id is not discoverable from the
  app, and a wrong id is the failure the old gate was built for.
- **A `.env` file for the variables.** Added later as an optional `.env.live`, see
  History. The key is refused in it, so it stays in the key file.

## Verification

- `scripts/tests/test_probe_anytype.py`: 19 tests, covering connection refused, a
  slow server, a missing key, a rejected key, other HTTP statuses, a non-JSON body,
  paging past 100 spaces, zero or two name matches, and the same space twice. Runs
  in `check.sh` and `check.ps1`.
- With Anytype closed, `live-env` prints "not answering" and returns 1. Checked on
  2026-12-21.
- Not yet run: a full live run against the new names. The live tests are run only on
  request.

## History

- 2026-12-21: recorded. Replaces the fixed ids in `live-env`, `live-fixtures`,
  `clear-live-fixtures`, `scratch_listing.py` and `bin/anyterm/tests/live_cli.rs`.
- 2026-12-21: an optional `.env.live` (or `ANYTERM_ENV_FILE`) is read by both
  `live-env` wrappers before the probe. It holds `ANYTERM_*` names only, a variable
  already set in the shell wins, except the two space ids, which the probe sets, and
  `ANYTERM_API_KEY` in it is refused. The
  example is `.env.live.example`.
- 2026-12-21: the live tests skip, not fail, when `ANYTERM_TEST_SPACE` is unset (ADR-0020).
  A variable that names a missing space still fails the test.
