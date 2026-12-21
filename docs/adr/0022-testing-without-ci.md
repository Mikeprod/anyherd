# ADR-0022: Testing, and no CI before v1

- Status: Accepted
- Date: not recorded for the decision (sections 1 and 10); 2026-12-19 (the local check script and the architecture and record checks)
- Deciders: user
- Design sections: 1 (non-goals), 10
- Supersedes: none
- Amended by ADR-0033: the CI and release workflows merge before the v1 release, not after it.

## Context

anyterm talks to a real Anytype instance. Its live tests change data, so they cannot run on
any machine without the scratch space set up. The user decided that CI and CD wait until
after v1.

## Decision

- **No CI/CD until after v1.** The user decided this. The CI and release work was kept out of v1
  (see ADR-0033).
- **Layers.** Each layer has its test kind:

  | Layer | Tool | What |
  |---|---|---|
  | filter parser | unit, table tests | valid and invalid strings |
  | planner | unit with an in-memory graph | cycles, already-in-target, decisions, re-plan |
  | executor | unit with `FakeBackend` | ordering, idempotence, failure stops, verify gate |
  | HTTP backend | request building and parsing tests, local test server | request shape, error mapping |
  | TUI | `update` unit tests, `insta` snapshots | keys, focus, selection, wizard screens |
  | end to end | scratch space, `#[ignore]` tests | a real move round trip |

- **Local checks.** `scripts/check.ps1` runs them in order: `cargo fmt --all --check`, clippy
  on library and binary code with `-D warnings`, clippy on all targets, `cargo test
  --workspace`, `scripts/check_modules_map.py` (drift of `docs/MODULES.md`),
  `scripts/check_architecture.py` (layering, ADR-0001), and `scripts/check_adr.py`
  (the decision records and their index, `docs/adr/README.md`).
- **Live tests** are `#[ignore]` and run only on the user's request, against the scratch
  spaces named in `ANYTERM_TEST_SPACE` (ADR-0020). The steps are in `docs/LIVE-TESTS.md`.
- Each milestone ends with `cargo test`, clippy with `-D warnings`, and `cargo fmt --check`
  passing.

## Consequences

- A change that passes `scripts/check.ps1` still needs a live run before a move feature is
  called verified. The ROADMAP records which live runs have happened.
- The live tests are the only check of the real API. Their results go in `docs/API-NOTES.md`
  and the ROADMAP.

## Alternatives considered

- A mock HTTP server crate. Not added (ADR-0003); the local test server does the job.
- Running live tests in CI. Not possible without the scratch space, and CI is deferred.

## Verification

- `scripts/check.ps1` itself, and the negative tests recorded in the commit history for each check.
