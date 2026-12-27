# ADR-0046: The repo checks run on every pull request, and can run in part

- Status: Accepted
- Date: 2026-12-26
- Deciders: user
- Design sections: 10
- Supersedes: none

## Context

The local check script (`scripts/check.sh`, `scripts/check.ps1`) runs the checks that guard the
repository: the module map, the CLAUDE.md size, the agent rules, the decision records, the
architecture, the app version and the links. CI ran only some of them. Its `checks` job ran
formatting, clippy and the module map on code changes, and the other repo checks were never run in
CI. `docs/DESIGN.md` said CI ran the local checks, which was not true.

## Decision

- CI runs the repo checks on every pull request, whether or not it changes code. The job is
  `repo-checks` in `.github/workflows/ci.yml`. It runs `scripts/check.sh` with the format, clippy
  and test steps skipped, because the `checks` and `test` jobs run those.
- The script lists its steps (`--list`) and runs part of them (`--only NAME`, `--skip NAME`;
  PowerShell: `-Only`, `-Skip`). A step name that the script does not print is an error, so a
  misspelling cannot run nothing or everything.
- The two scripts keep the same steps in the same order. The `check scripts match` step fails when
  they differ.
- The step list lives only in the scripts. The docs say how to run the script and do not repeat it.

## Consequences

- Every pull request runs the repo checks, so a failing check blocks the merge.
- A new check is added in both scripts, and the parity step fails until both have it.
- Running a part of the checks is a convenience. The full script is the gate, and a pull request
  is checked by CI with all of its steps that need no compiler.

## Alternatives considered

- Run the whole script in CI, including cargo. Rejected: the format, clippy and test jobs already
  run those on each platform, and running them twice costs time for no gain.
- Keep the check list in the docs. Rejected: it drifted, and this record exists because of that.

## Verification

- `scripts/tests/test_check_scripts.py` checks that the two scripts agree.
- The `repo-checks` job runs on the pull request that adds it. Its first run is the check of this
  change.

## History

- 2026-12-26: Accepted with the change that added the job and the options.
