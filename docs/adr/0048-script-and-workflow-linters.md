# ADR-0048: Linters for the scripts and the workflow files

- Status: Accepted
- Date: 2026-12-28
- Deciders: user
- Design sections: 10
- Supersedes: none

## Context

Only the Rust code is linted: `cargo fmt --check` and `cargo clippy -D warnings` run in CI. The
Python scripts in `scripts/`, `.devcontainer/` and `docs/media/`, the shell scripts, the PowerShell
scripts and the GitHub workflow files have no linter or formatter. A mistake in a workflow shows
only when the workflow runs, and a shell mistake such as an unquoted variable shows only when the
script fails.

Issue #31 (milestone 0.3, CI security) asks for a workflow linter, and for the Python, shell and
PowerShell scripts to be checked for format and lint in a job that does not block. The
Python scripts run on Python 3.11, the oldest version still in security support, and the local
default is 3.13 (`.python-version`). The check must give the same answer on a developer's machine,
in the dev container and in CI.

The tools are developer tools that run outside the build. They are not dependencies of the crates
and are not in ADR-0003.

## Decision

- Python: `ruff` checks and formats the Python files. Its rules and the target version (3.11) are in
  `pyproject.toml`. `uv` runs it, so no Python environment is needed. CI runs ruff pinned to
  version 0.17.8.
- Shell: `shellcheck` checks the `.sh` files, with `shell=bash` and the other settings in
  `.shellcheckrc`. `shfmt` checks their format, with the indent in the `[*.sh]` section of
  `.editorconfig`.
- PowerShell: `PSScriptAnalyzer` checks the `.ps1` files, with the rules in
  `PSScriptAnalyzerSettings.psd1`.
- Workflows: `actionlint` checks every file in `.github/workflows`. It runs in the job
  `workflow-lint` of `.github/workflows/ci.yml`, and its image is pinned by digest. This job blocks
  a pull request.
- The job `script-lint` in `.github/workflows/ci.yml` runs ruff, shellcheck, shfmt and
  PSScriptAnalyzer and writes every finding to the job summary. It has `continue-on-error`, so it
  never fails a pull request or a release. It must not be made a required check until its findings
  are cleared.
- The tools are not steps of `scripts/check.sh` or `scripts/check.ps1`. A finding in a script
  would otherwise fail the local check, and a step in both scripts would need the tools on every
  Windows machine.
- Local Python is 3.13 (`.python-version`). The scripts in CI run on 3.11, set in each job that runs a
  script with `actions/setup-python`. The minimum supported version is 3.11.
- The dev container installs `uv`, ruff, shellcheck, shfmt and the PSScriptAnalyzer module (see
  `.devcontainer/post-create.sh`).

## Consequences

- A rule change is a change to the config file, reviewed in its own commit.
- A version bump of ruff is made in two places: the CI job and the dev container. The dev
  container installs the newest ruff, so bump it to the CI version when the two disagree.
- shfmt is installed from apt and PSScriptAnalyzer is the one the runner image ships, so their
  versions follow the image. A change in the image can change the report without a change in the repo.
- The report job is not a gate. Its findings are cleared by the authors, and the report shows them
  on each run until they are. At the time of this record the report shows 20 ruff findings, 14 files
  that ruff format would change, and one shellcheck warning (SC2337) in `scripts/check.sh`.
- Making the script job blocking is a change to this record. It is made only when the report is clean.
- `actionlint` blocks, because a broken workflow fails at the point it runs, and the release
  workflow depends on `ci.yml`.

## Alternatives considered

- **black, flake8 and isort for Python.** Rejected: ruff covers the lint and the format with one tool
  and one configuration, and it is faster.
- **pylint or mypy.** Rejected for now: the scripts are small standard-library programs, and no type
  checking has been asked for.
- **A blocking script job now.** Rejected: its first run would fail every pull request on the
  existing findings.
- **The tools as steps of `scripts/check.sh` and `scripts/check.ps1`.** Rejected for now, for the
  reasons in the decision. ADR-0046 requires both scripts to keep the same steps.
- **pre-commit hooks.** Rejected: the repo already uses `.githooks` for the commit message, and CI
  runs the same checks on every pull request.
- **A `[project]` table with development dependencies in `pyproject.toml`.** Rejected: it would add
  Python dependencies to the project, which the approved list does not cover. `uv` runs the tools
  without adding them.
- **shellcheck from PyPI (`shellcheck-py`).** Rejected: the runner's own shellcheck is used, so CI
  needs no extra package.

## Verification

- `ruff check` and `ruff format --check` were run locally with version 0.17.8. The results are in the
  findings above.
- `shellcheck` was run locally on the `.sh` files, through the `shellcheck-py` package in `uvx`.
  It reported one warning (SC2337).
- `actionlint` was run locally with the pinned image digest on every workflow file, with exit status
  0.
- `scripts/checks/check_adr.py` passes with this record.
- Not run yet: `shfmt` (not installed on the development machine), `PSScriptAnalyzer` (installing
  the module was not permitted on the development machine), and every new CI job. The first run of
  `workflow-lint`, and of `script-lint` on the pull request, is the check of this record.

## History

- 2026-12-28: Accepted with the change that added the configuration files, the `workflow-lint` and
  `script-lint` jobs, and the devcontainer installs.
