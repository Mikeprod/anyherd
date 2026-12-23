# ADR-0041: The default scratch space names are anyherd-test-source and anyherd-test-target

- Status: Accepted
- Date: 2026-12-23
- Deciders: user
- Design sections: 10 (the live-test setup is part of the test tooling)
- Supersedes: the scratch-space names in ADR-0040 ("The scratch spaces ... keep their names") and the default names in ADR-0038. The fixture object names (`anyterm-fixture-*`) in ADR-0040 are superseded too. Both records are otherwise unchanged

## Context

ADR-0040 kept the scratch space names `anyterm-test-source` and `anyterm-test-target`,
because the scripts and tests find the spaces by name (ADR-0038). That was the
safe choice while the project was called anyterm. The project is now anyherd, and
the default names still say anyterm.

The maintainer has renamed the two spaces in the local Anytype app to
`anyherd-test-source` and `anyherd-test-target` on 2026-12-23, before this change.
The names are only defaults: `ANYHERD_TEST_SPACE_NAME` and
`ANYHERD_TARGET_SPACE_NAME` still override them.

## Decision

- The default names are `anyherd-test-source` and `anyherd-test-target`. The probe,
  the live tests, the probe's test suite, the helper scripts, the media tapes and
  the docs use them.
- The fixture objects use the `anyherd-fixture-` prefix. The fixture and clear scripts
  and the live tests select by that prefix. The objects already in the spaces under
  the old prefix are not renamed by this record (see Consequences).
- A developer whose spaces still have the old names does not need code changes.
  Either rename the spaces in Anytype, or set the two env vars to the old names
  (`docs/LIVE-TESTS.md`, "Create the two scratch spaces").

## Consequences

- Fixture objects made under `anyterm-fixture-` are not found by the scripts. The
  fixtures script creates new `anyherd-fixture-*` objects, and the old ones stay in the
  spaces until they are renamed or deleted by hand.
- A setup with the old space names fails the probe with "No space named
  'anyherd-test-source'" until the spaces are renamed or the env vars are set. The
  probe names the missing space, so the fix is visible.
- `docs/DEVELOPMENT.md`, `docs/LIVE-TESTS.md`, `.env.live.example` and the media
  tapes now show the new names. Earlier records and the status log keep the old
  names, because they record what was true then.

## Alternatives considered

- **Keep the old names and document the override.** Rejected by the maintainer, who
  renamed the spaces.
- **Keep the fixture prefix `anyterm-fixture-`.** Rejected by the maintainer: the
  project is anyherd, and the fixtures should say so.

## Verification

- Not yet run: the live tests under the new names. The probe and its unit tests are
  run by `scripts/check.ps1`.

## History

- 2026-12-23: recorded.
