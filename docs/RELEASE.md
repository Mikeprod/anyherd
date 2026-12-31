# Releasing Anyherd

Developer guide for the CI pipeline and for cutting a release. Design decision: `docs/DESIGN.md` sections 1 and 10. Pipeline decision: `docs/adr/0039-release-pipeline.md`.

## What runs when

| Event | Workflow | What it does |
|---|---|---|
| Pull request | `ci.yml` | Commit subjects must be Conventional Commits; changelog entry or `no-changelog` label; DCO sign-off; licence and advisory check (`cargo deny check advisories licenses`), so a known vulnerability fails the pull request; actionlint on `.github/workflows` (`workflow-lint`); `cargo fmt --check`, `cargo clippy -D warnings`, module-map drift check; `cargo test --workspace` on Linux, Windows and macOS. The licence, fmt, clippy, module-map and test jobs are skipped when the pull request changes only `docs/`, `.github/` or a root `*.md` file; the commit, changelog and DCO checks still run |
| Pull request | `ci.yml` (`script-lint`) | ruff, shellcheck, shfmt and PSScriptAnalyzer report on the Python, shell and PowerShell scripts in the job summary. The job never fails a pull request or a release, and must not be made a required check. See [ADR-0048](adr/0048-script-and-workflow-linters.md) |
| Push to `main` | `ci.yml` | Same as pull request, with the same skip for docs-only and CI-only pushes |
| Push to `main` (docs paths) | `docs.yml` | Builds the documentation site and deploys it to GitHub Pages |
| Every night, 03:17 UTC | `nightly.yml` | Builds all binaries from `main` and publishes them as a new pre-release tagged `nightly-<date>-<sha7>`, keeping the newest 10 (skipped when the newest nightly was built from this commit, or when every change since then is under `docs/`, `.github/` or a root `*.md` file). See [ADR-0042](adr/0042-nightly-tags-per-build.md) |
| Monday, 05:23 UTC | `audit.yml` | `cargo deny check advisories bans sources` against `deny.toml` |
| Tag `v*.*.*` | `release.yml` | Reruns `ci.yml`, checks the tag matches the version in `Cargo.toml` and the five inter-crate pins, builds the binaries (`build.yml`), creates the GitHub Release, then publishes the crates to crates.io |

Live tests (`#[ignore]`, `docs/LIVE-TESTS.md`) never run in CI. They need a real Anytype instance and a scratch space, and they run only on request.

## Release artifacts

Each release has these files on the GitHub Release:

- `anyherd-<version>-x86_64-unknown-linux-gnu.tar.gz`
- `anyherd-<version>-x86_64-unknown-linux-musl.tar.gz` (static, for any x86-64 Linux)
- `anyherd-<version>-aarch64-unknown-linux-gnu.tar.gz` (Linux on ARM)
- `anyherd-<version>-aarch64-apple-darwin.tar.gz` (Apple silicon)
- `anyherd-<version>-x86_64-apple-darwin.tar.gz` (Intel Mac)
- `anyherd-<version>-x86_64-pc-windows-msvc.zip`
- `anyherd-<version>.cdx.json` (software bill of materials, CycloneDX)
- `SHA256SUMS.txt`

Each archive holds the `anyherd` binary (`anyherd.exe` on Windows) and `README.md`. The archives carry a build provenance attestation. Check one with:

```bash
gh attestation verify anyherd-0.2.0-x86_64-unknown-linux-gnu.tar.gz --repo Mikeprod/anyherd
```

Tags with a hyphen, such as `v0.2.0-rc.1`, are marked as pre-releases.

Release notes come from `CHANGELOG.md`, not from commit messages. See the Changelog section below.

Binaries are not code-signed. macOS Gatekeeper and Windows SmartScreen may warn on first run.

## Crates

The workspace publishes six crates to crates.io, in this order: `anyherd-core`, `anyherd-backend`, `anyherd-move`, `anyherd-cli`, `anyherd-tui`, `anyherd`. `cargo install anyherd` installs the binary from there. The crates share one version, and each inter-crate path dependency in the workspace `Cargo.toml` also states that version, because crates.io needs it. `scripts/release.*` and the **check tag matches Cargo.toml** job keep those five pins equal to the workspace version.

Each crate has its own `README.md`, which Cargo picks up by its name and crates.io shows on the crate's page. crates.io keeps the readme of each published version, so a change shows only after the next release. Use full `https://` links in these files. They are not covered by the default link check.

The **publish crates to crates.io** job runs only for tags without a hyphen and waits for approval in the `crates-io` environment. It authenticates with trusted publishing (ADR-0049): the job exchanges its workflow identity for a short-lived crates.io token, so no secret is stored. A published version cannot be removed from crates.io, only yanked, so the approval is the last check before it goes out.

## Cutting a release

1. Merge the release work into `main` and make sure CI is green there. Check that `CHANGELOG.md` has the release's entries under `## [Unreleased]`. If the first-run settings file (`NEW_CONFIG` in `crates/cli/src/config.rs`) changed since the last release, save it in `crates/cli/tests/settings/` as `v<version>.toml` and merge that first. A test then checks that every later release still loads it (ADR-0050). To write the file, run Anyherd once with `XDG_CONFIG_HOME` set to an empty temporary folder.
2. On `main`, with a clean working tree, run:

   ```powershell
   powershell -ExecutionPolicy Bypass -File scripts/release.ps1 -Version 0.2.0
   ```

   On Linux or macOS, use the shell version instead:

   ```bash
   bash scripts/release.sh 0.2.0
   ```

   Both scripts do the same steps. The script refuses to run if `[Unreleased]` is empty. Otherwise it sets the version in `Cargo.toml` and the five inter-crate pins, updates `Cargo.lock`, renames `[Unreleased]` to `[0.2.0] - <today>` (with a fresh empty `[Unreleased]` above it), runs the local checks, commits `chore(release): v0.2.0` with those three files, and creates the annotated tag `v0.2.0`. It does not push.
3. Push the commit and the tag. Pushing the tag starts the release:

   ```powershell
   git push origin main
   git push origin v0.2.0
   ```

4. Approve the **crates-io** deployment when the run asks for it, then watch the **Release** run in the Actions tab. When it finishes, the release appears under Releases with the archives, the checksums, the SBOM and the `[0.2.0]` section of `CHANGELOG.md` as its notes, and the crates appear on crates.io.

If `CHANGELOG.md` has no non-empty section for the tag's version, the **check tag matches Cargo.toml** job fails and nothing is built or published.

If a run fails before the publish job, nothing is published. Fix the cause, then delete the tag locally and remotely (`git tag -d v0.2.0`, `git push origin :refs/tags/v0.2.0`), and start again from step 2. Once a release is published, do not reuse its version number. Cut a new one.

If the GitHub Release is published but the crates job fails part way, the crates already uploaded stay on crates.io. Fix the cause and publish the remaining crates from a checkout of the tag, in the same order, with `cargo publish -p <crate> --locked`. Do not re-tag.

## Documentation site

`scripts/docs/build_docs_site.py` builds the site from `docs/` with mdBook, and adds the rustdoc output under `api/`. The site lists its pages by name, so a new page under `docs/user/` or `docs/` is not shown until it is added to that script. The decision records are listed on their own, folded under **Decisions (ADRs)** in the menu. The colours, fonts and favicon are in `docs/site/`. The workflow publishes the `main` branch only; a release does not yet get its own copy of the docs.

To build it locally, install mdBook 0.5.4 and run `python -I scripts/docs/build_docs_site.py`. Open `target/docs-site/html/index.html`.

## Changelog

`CHANGELOG.md` follows Keep a Changelog. Add an entry under `## [Unreleased]` in the same change as the feature or fix, using these headings: Added, Changed, Deprecated, Removed, Fixed, Security. Write each entry for a user of Anyherd, not for the code reviewer.

CI enforces the entry on every pull request: the **changelog entry** job fails unless the pull request changes `CHANGELOG.md`. Use the `no-changelog` label for docs-only, CI-only or internal changes. Dependabot pull requests are exempt. The label must exist in the GitHub repository before it can be applied.

Release notes are the section for the tagged version. `scripts/release/changelog_notes.py` prints it and fails when it is missing or empty. The release helper and the release workflow both use this script, so a release cannot be tagged or published without notes.

## Checking the pipeline locally

Run the same checks as CI:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
python -I scripts/checks/check_modules_map.py
cargo deny check
cargo package --workspace --locked
```

`cargo package --workspace` packages every crate and builds each one from its packaged files, resolving the other workspace crates from the packaged versions. That is how the crates.io job checks them before it publishes.

`cargo deny` needs the `cargo-deny` tool (`cargo binstall -y cargo-deny`, or `cargo install cargo-deny --locked` without cargo-binstall; see [Developing](DEVELOPMENT.md)).
