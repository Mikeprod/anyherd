# CLAUDE.md: anyherd

Terminal UI for Anytype: browse, filter, select, bulk-edit, and move objects between spaces with their dependencies.

## Read first

- `docs/DESIGN.md` describes the current design: architecture, keybindings, the move flow and safety rules. Each decision it relies on is a record in `docs/adr/` (index: `docs/adr/README.md`), and the status of each milestone is in `docs/ROADMAP.md`. Read the design and the records for the area before any change.
- `docs/MODULES.md` maps where each module and function lives. Use it to find code; it does not record decisions.
- Items marked **[verify]** in the design are unconfirmed. Do not implement against them until `docs/API-NOTES.md` records the answer.
- If the design and the code disagree, stop and ask which is right. Do not silently pick one.

## Tools

Full setup, with install commands for Windows, Linux, macOS and the dev container, is in `docs/DEVELOPMENT.md`. The short list:

- Rust via rustup. `rust-toolchain.toml` (channel `stable`) installs rustfmt, clippy and llvm-tools-preview. Windows also needs the MSVC C++ build tools.
- `cargo binstall -y cargo-insta cargo-llvm-cov` (for `cargo insta review` and coverage). This needs `cargo-binstall`, installed once with `cargo install cargo-binstall --locked`. Without it, use `cargo install cargo-insta --locked` and `cargo install cargo-llvm-cov --locked`.
- Python 3.8 or newer. Scripts run it as `python -I` (PowerShell) or `$PYTHON -I`, default `python3` (bash).
- PowerShell 5.1 on Windows, or bash and curl on Linux and macOS.
- The Anytype desktop app, only for the live tests.

Check the setup with `scripts/check.ps1` or `scripts/check.sh` once the tools are installed.

## Commands

Run `scripts/check.ps1` (Windows PowerShell) or `scripts/check.sh` (bash or zsh on Linux and macOS) for the checks below plus the module map, architecture, decision record and user doc link checks. It stops at the first failure.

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

The Anytype app version is part of every live-test and API fact. Record the version
the app reported (its file version, `Anytype.exe` under
`%LOCALAPPDATA%\Programs\anytype`, and the app's start time) with each live run and
each rate-limit or API finding. An investigation of the API limits runs against one
pinned version: write the pinned version at the top of the record, and do not compare
numbers across versions without saying so. A finding without a version is not
confirmed for the current app.

## Hard rules

1. **Never touch a real space in tests or during development.** Integration tests may only use the space named in `ANYHERD_TEST_SPACE`. If that variable is unset, skip the test.
2. **Never delete source objects without a passing verify** in the same run. The executor must check this in code, not only in the UI.
3. **Dry run is the default** for every bulk action. Do not add a path that skips the plan.
4. **No IO in `core` or in `update`/`render`.** The planner, filter parser and TUI state logic must stay pure so they can be tested without a backend.
5. **Never log secrets.** The API key is read from env or a key file and must be redacted in `tracing` output.
6. **Do not invent API endpoints or fields.** Use only endpoints listed in `docs/API-REFERENCE.md`, with the live evidence in `docs/API-NOTES.md`. If it is missing, add a spike task instead of guessing.
7. **Do not add dependencies** outside the list in `docs/DESIGN.md` section 2 without asking first.

## Conventions

- Workspace layout and crate boundaries as in `docs/DESIGN.md` section 2. `tui` depends on `move`, `move` on `backend`, `backend` on `core`. Never the reverse.
- Errors: `thiserror` in library crates, `anyhow` in the binary.
- Async: `tokio`. Side effects go through `Cmd`s, results come back as `Msg`s.
- Tests live next to the code (`#[cfg(test)]`); snapshot files live beside their test module, in `crates/tui/src/render/tests/snapshots/`.
- Commit messages follow Conventional Commits: `type(scope): description`, with the description in the imperative mood and no full stop, one logical change per commit. Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`. The scope is the crate or area, for example `feat(core): add filter parser`. Use `!` after the type or scope, or a `BREAKING CHANGE:` footer, for a breaking change. A commit that adds or changes a record in `docs/adr` says so in its body.
- Amend, do not pile up. When a commit that is not yet merged needs a correction (a missed file, a typo, a wrong description, a failing check), change that commit instead of adding a new commit that edits the same content. Amend the last commit with `git commit --amend`. For an older commit, use `git commit --fixup=<sha>` and then `GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash <base>`. Reword the message when the description no longer matches the change. Each commit must still hold one logical change after the edit. Rewrite history only on your own feature branch, push it with `git push --force-with-lease`, and never rewrite `main`. A correction that belongs to a separate change still gets its own commit.
- Keep functions small. If a function needs a comment to explain what it does, rename it.
- Comments carry no dates. Dates of decisions and observations go in `docs/adr` or `docs/API-NOTES.md`. Mention an ADR in a comment only when the behaviour is unexpected for a developer and the ADR explains why it is that way.
- Changelog: any change a user of anyherd would notice (a feature, a fix, a changed key, flag, config key or message, a removal) adds an entry under `## [Unreleased]` in `CHANGELOG.md` in the same change. Docs-only, CI-only and internal refactors do not need one. Write the entry for a user, not for the reviewer. CI fails a pull request that does not touch `CHANGELOG.md` unless it has the `no-changelog` label. See `docs/RELEASE.md`.
- Branches: every fix or feature starts on its own branch cut from the latest `main`. Never commit on `main` directly. Name the branch by type and topic, for example `fix/<topic>` or `feat/<topic>`. Merge it back into `main` through a pull request.

## Workflow for each milestone

1. Read the milestone in `docs/ROADMAP.md`, and the open questions (issues labelled `question` in the GitHub project).
2. Write the failing tests first for the planner, executor and filter parser.
3. Implement until `cargo test --workspace` passes. Run the agents that the change needs, as `docs/AGENTS.md` lists (the filter, planner, CLI and backend reviewers, and `docs-drift-keeper` for module and live-test changes).
4. Run clippy and fmt. Fix all warnings.
5. If a decision changed, add a record in `docs/adr` (from `TEMPLATE.md`), update `docs/DESIGN.md` where it describes the change, and set the status in `docs/ROADMAP.md`. Say so in the commit message.
6. Align the user docs in `docs/user/` (and `README.md` where it applies) with the feature, as the Documentation section below requires. Then run `user-docs-checker`.
7. Before each commit, run `safety-rules-reviewer` on the diff and fix its violations. Summarise what changed, what is still unverified, and what the user needs to run. The agents and when to run them are in `docs/AGENTS.md`.

## Documentation

- When a new feature is implemented and its tests pass, the user docs in `docs/user/` (and `README.md` if it mentions the feature) must describe it in the same change: keys, CLI flags, config keys, messages and paths, as the code now does.
- Check the docs against the code, not the design. Take key names from `crates/tui/src/render/help.rs` and the key handlers, flags from `anyherd --help`, and messages from the source that prints them.
- A part whose manual check is still open (its row in the Verification debt table in `docs/ROADMAP.md`) gets a status note in the user doc, as `docs/user/tui.md` does for the log viewer.
- Do not document a config key or feature the code does not read or build.
- Run the link and anchor check on the user docs before reporting the change as done.

## Logs and backups

When the user asks to check move logs, backups or Bin-restore logs, go straight to the folder below. Do not search the disk or the repo for them.

- Windows: `%USERPROFILE%\.local\share\anyherd\` (`moves\` for move logs, `backups\` for backups).
- Linux and macOS: `$XDG_DATA_HOME/anyherd/` when set, otherwise `~/.local/share/anyherd/`.

The folder is documented in `docs/user/move.md` ("Where the logs and backups are"). Read that section only if the folder is missing or empty.

## Asking the user

Ask before:
- choosing between the HTTP API and gRPC for a move
- enabling source deletion (milestone M6)
- changing defaults that affect data safety (what the planner does with an undecided dependency, backup behaviour)
- adding any dependency not listed in the design

Do not ask about things the design already decides.
