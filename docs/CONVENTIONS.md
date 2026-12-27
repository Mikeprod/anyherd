# Conventions, commands and documentation

The rules here are the working conventions. The hard rules are in the root
[CLAUDE.md](../CLAUDE.md). The workflow and the agents are in [AGENT-WORKFLOW.md](AGENT-WORKFLOW.md).

## Commands

Run `scripts/check.ps1` (Windows PowerShell) or `scripts/check.sh` (bash or zsh on Linux and macOS). The script stops at the first failure. `--list` prints its steps; `--only NAME` runs one step and `--skip NAME` leaves one out (PowerShell: `-Only`, `-Skip`). The steps themselves are the single list of checks: this file does not repeat them.

```bash
cargo build --workspace
cargo test --workspace                      # unit + snapshot tests, no live Anytype needed
cargo clippy --workspace -- -D warnings
cargo fmt --all --check
cargo insta review                          # after intentional UI changes
scripts/coverage.ps1                        # line coverage (needs cargo-llvm-cov); writes target/coverage/
scripts/coverage.sh                         # the same, for bash or zsh (--no-html skips the HTML report)
```

Live integration tests are `#[ignore]` and need `ANYHERD_TEST_SPACE` (a scratch space) and a running Anytype instance. Run them only when the user asks, and follow `docs/LIVE-TESTS.md` for the setup (`scripts/live-env.ps1` and `scripts/live-fixtures.ps1` in PowerShell, `scripts/live-env.sh` and `scripts/live-fixtures.sh` in bash or zsh).

## Conventions

- Workspace layout and crate boundaries as in `docs/DESIGN.md` section 2 and ADR-0001. `tui` depends on `move`, `move` on `backend`, `backend` on `core`. Never the reverse.
- Errors: `thiserror` in library crates, `anyhow` in the binary.
- Async: `tokio`. Side effects go through `Cmd`s, results come back as `Msg`s.
- Tests live next to the code (`#[cfg(test)]`); snapshot files live beside their test module, in `crates/tui/src/render/tests/snapshots/`.
- Commit messages follow Conventional Commits: `type(scope): description`, with the description in the imperative mood and no full stop, one logical change per commit. Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`. The scope is the crate or area, for example `feat(core): add filter parser`. Use `!` after the type or scope, or a `BREAKING CHANGE:` footer, for a breaking change. A commit that adds or changes a record in `docs/adr` says so in its body.
- Amend, do not pile up. When a commit that is not yet merged needs a correction (a missed file, a typo, a wrong description, a failing check), change that commit instead of adding a new commit that edits the same content. Amend the last commit with `git commit --amend`. For an older commit, use `git commit --fixup=<sha>` and then `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash <base>`. Reword the message when the description no longer matches the change. Each commit must still hold one logical change after the edit. Rewrite history only on your own feature branch, push it with `git push --force-with-lease`, and never rewrite `main`. A correction that belongs to a separate change still gets its own commit.
- Keep functions small. If a function needs a comment to explain what it does, rename it.
- Comments carry no dates. Dates of decisions and observations go in `docs/adr` or `docs/API-NOTES.md`. Mention an ADR in a comment only when the behaviour is unexpected for a developer and the ADR explains why it is that way.
- Changelog: any change a user of anyherd would notice (a feature, a fix, a changed key, flag, config key or message, a removal) adds an entry under `## [Unreleased]` in `CHANGELOG.md` in the same change. Docs-only, CI-only and internal refactors do not need one. Write the entry for a user, not for the reviewer. CI fails a pull request that does not touch `CHANGELOG.md` unless it has the `no-changelog` label. See `docs/RELEASE.md`.
- Branches: every fix or feature starts on its own branch cut from the latest `main`. Never commit on `main` directly. Name the branch by type and topic, for example `fix/<topic>` or `feat/<topic>`. Merge it back into `main` through a pull request.
- Each crate's size limit and rules are in its `CLAUDE.md`. The check script enforces the limits (`scripts/checks/check_claude_md_size.py`).

## Documentation

- When a new feature is implemented and its tests pass, the user docs in `docs/user/` (and `README.md` if it mentions the feature) must describe it in the same change: keys, CLI flags, config keys, messages and paths, as the code now does.
- Check the docs against the code, not the design. Take key names from `crates/tui/src/render/help.rs` and the key handlers, flags from `anyherd --help`, and messages from the source that prints them.
- A part whose manual check is still open (its row in the Verification debt table in `docs/ROADMAP.md`) gets a status note in the user doc, as `docs/user/tui.md` does for the log viewer.
- Do not document a config key or feature the code does not read or build.
- Run the link and anchor check on the user docs before reporting the change as done.
- Design sections are split by crate. A change to a crate's design goes in that crate's `DESIGN.md`; the section number stays the same, so references still resolve.
