# Split roadmap: should anyherd's crates become separate projects or be published?

Status: **option B chosen 2026-12-20; an outside user is named.** ADR-0035 is accepted. Phase 2 is done (2026-12-20): the command line is in `crates/cli`, and the copy run is in `anyherd-move`. Phases 0, 1 and 3 are not started. The "Current state" section describes the code before phase 2.

## Decisions (2026-12-20)

1. **Option B:** one repo, publish all five crates.
2. **Outside user:** yes. The user has a named outside user who needs the libraries (`core`, `backend`, `move`), so option A is not needed.
3. **The CLI must not depend on the TUI.** Phase 2 precondition, recorded in ADR-0035 (accepted). Placement, as decided there:
   - `copy_run.rs` (the copy and move-log run, `copy_objects` and `copy_objects_decided`) moves to `anyherd-move`. Its only TUI types are `ObjectNames` (a name lookup, moves with it) and `ObjectFailure`, which is used only by `checks_of`. `checks_of` stays in the TUI, or returns plain errors that the TUI wraps.
   - `ProfileBackend` stays in the TUI. `bin/anyherd/src/profiles.rs` gets its own struct for opened profiles, and `main.rs` converts it into `ProfileBackend` only when it calls `anyherd_tui::run`.
   - Check after the change: `cargo tree -p anyherd-cli` lists no `ratatui` or `crossterm`.
4. **Backup and export commands come after the split.** The backup and export plan in `docs/ROADMAP.md` then puts its module in `crates/cli`. Phase 1 of that plan waits for Phase 2 here.

This file asks one question: how far should the crates in this repo be split or published? It sets out the options with their pros and cons. The user chooses, then the chosen phases are run.

## Current state (checked 2026-12-20)

- Workspace members: `crates/core` (`anyherd-core`), `crates/backend` (`anyherd-backend`), `crates/move` (`anyherd-move`), `crates/tui` (`anyherd-tui`), and `bin/anyherd` (package `anyherd`, the binary).
- The CLI is not a crate. It lives in `bin/anyherd/src/`: `main.rs`, `list.rs`, `move_cmd.rs` (with `move_cmd/plan.rs` and `move_cmd/schema.rs`), `setup/`, `config.rs`, `profiles.rs` and `profile_edit.rs`. `profiles.rs` and `profile_edit.rs` are new since the 2026-12-12 plan; they back `anyherd profile add|default|remove` (ADR-0021, and `toml_edit` approved 2026-12-17, ADR-0003).
- **The CLI depends on the TUI crate.** `move_cmd.rs` calls `anyherd_tui::copy_objects` so that the CLI move runs the same copy as the TUI. `profiles.rs` uses `anyherd_tui::ProfileBackend`. `main.rs` calls `anyherd_tui::run`. A `anyherd-cli` crate built as the plan says would therefore pull in `ratatui` and `crossterm`. This was not in the 2026-12-12 plan and is the largest obstacle to option B.
- `publish = false` is still set once in `[workspace.package]`, and each crate has `publish.workspace = true`.
- Path dependencies still have no `version`. No crate has `description`, `license`, `repository`, `readme`, `keywords`, `categories` or `rust-version`.
- Layering is enforced by `scripts/check_architecture.py` (`ALLOWED` map, ADR-0001). The binary is allowed to depend on all four libraries. A new `anyherd-cli` crate needs its own row in `ALLOWED` and a section in ADR-0001.
- The test helpers are private to each crate: `crate::test_server` in `crates/backend`, and `tests/common` in `crates/move`. The live tests need the scratch spaces from `scripts/live-env.*` and `scripts/live-fixtures.*`, which sit at the repo root.

## What changed since 2026-12-12

- **ADR-0033 (2026-12-20):** The CI and release work merges into `main` before the v1 release. That work holds the MIT licence, package metadata, release workflows, the release scripts, the changelog rule, the DCO and Conventional Commits checks, and the contribution and security files. So a LICENSE and some metadata will exist on `main` soon. The old "there is no LICENSE file" note is true today and stops being true at that merge. Phase 1 should start after that merge, not before it.
- **V1 open items (2026-12-20):** the live checks and the screen checks in the V1 table of `docs/ROADMAP.md` have passed, except the mixed selection move run, the move log check and the branch merge. V1 was waiting on the CI and release merge.
- **ADR-0034 (2026-12-20):** the user doc link and anchor check is in place (`scripts/`). A split has to keep it working in every repo that ships user docs.
- **Backup and export plan (`docs/ROADMAP.md`, after V1):** adds `anyherd backups list|show|check` (Phase 1), a restore command that needs a decision first (Phase 2), and `anyherd export` (Phase 2B). All of it is CLI code. That plan says the backup module goes into `crates/cli` if the CLI split is done first. That link is conditional on the choice below.
- **Removed:** the V1 manual check list. Nothing here depends on it.
- **Stale note dropped:** the 2026-12-12 note said `docs/DESIGN.md` section 2 does not list the `move` crate. Its tree does list it now (`crates/move/`). ADR-0001 describes four library crates plus the binary.

## Facts that bear on any split

- **Dependency direction:** `tui -> move -> backend -> core`, with `core` pure. Splitting does not change this. The CLI sits above `move` only if it stops calling into `tui` (see above).
- **Shared documentation:** `DESIGN.md`, `docs/adr/`, `ROADMAP.md`, `API-NOTES.md`, `LIVE-TESTS.md`, `MODULES.md` and `docs/user/` describe the whole application. A split decides where each file goes.
- **Shared tooling:** `scripts/check.ps1` and `check.sh`, `check_architecture.py`, `check_modules_map.py`, `check_adr.py`, the link check, and the review agents in `docs/AGENTS.md` all assume one repo.
- **Live tests:** they need one scratch space per run (`ANYHERD_TEST_SPACE`) and a running Anytype. Any split has to decide who runs them and where the fixtures live.
- **Versioning:** the five crates have one version today (`version.workspace`). A lockstep release keeps that. Separate repos give each crate its own version and its own dependency bumps.
- **Publishing is permanent.** A crates.io version cannot be deleted, only yanked. Crate names (`anyherd-core` and the rest) have not been checked for availability.

## Options

### A. One repo, not published (status quo)

- Pros: no release work and no public API promise. One PR can change the planner, the executor and the TUI together. One CI run and one set of docs and ADRs. The layering is checked on every run. No names are claimed on crates.io.
- Cons: other people cannot depend on the libraries from crates.io. `cargo install anyherd` does not work. It can be installed from git, but that is not a release. The crate boundaries are a convention for outsiders, with no semver signal.

### B. One repo, publish all five crates (the 2026-12-12 plan)

- Pros: `core`, `backend` and `move` become reusable from crates.io, for other Anytype tools. `cargo install anyherd` works. Development stays in one repo.
- Cons: every published version is permanent. Each release needs five crates published in dependency order, each with a changelog. The public API of all five needs review (`pub` surface, `missing_docs`). The CLI must be extracted, and it depends on the TUI today, so the TUI must be decoupled first (new ADR). Publishing the CLI library then carries `ratatui` and `crossterm` unless that is fixed. Live test code ships inside the packages unless it is excluded.

### C. Several repos, one per crate or per layer

- Pros: each crate has its own release cadence and CI. The layering is enforced by the repo boundary as well as by the script. Outside contributors can work on one piece.
- Cons: a feature that touches `core`, `move` and `tui` needs three PRs and three releases. During development the crates need `[patch]` or path overrides to build together. `DESIGN.md`, the ADRs, `API-NOTES.md` and `LIVE-TESTS.md` must be split or copied. `check_architecture.py`, `check_modules_map.py`, `check_adr.py`, the link check, the review agents and the CI run once per repo. The private test helpers need a shared test-support crate or copies. The one-branch-per-feature workflow in `CLAUDE.md` gets slower. The user docs no longer sit in one place.

### D. One repo, publish only the libraries below the UI

Publish `anyherd-core`, `anyherd-backend` and `anyherd-move`. Keep `anyherd-tui`, the CLI and the binary unpublished in this repo.

- Pros: gives other tools the Anytype client and the planner without the UI. Three crates to review and release, not five. The CLI does not need to be extracted or decoupled from the TUI for the first release. Option B stays open for later.
- Cons: `cargo install anyherd` still does not work from crates.io. The release mechanics (LICENSE, metadata, changelog, semver, permanent versions) are the same as B, for three crates. The `move` crate's API must be stable enough to publish, and it is not reviewed for that yet.

## Recommendation (for the user to decide)

- No external user of the libraries has been named. Without one, publishing (B or D) adds permanent release work with no current benefit.
- My recommendation: **A now**. Revisit **D** after V1 ships, once the CI and release work is merged and the release pipeline exists. Choose **B** only if `cargo install anyherd` from crates.io matters, and only after the CLI no longer depends on the TUI.
- I do not recommend **C**. It multiplies every check and every doc for a project with one developer and one repo.

## Decisions the user needs to make

1. Which option: A, B, C or D.
2. If B or D: is there a named outside user for `core`, `backend` or `move`? If there is not, A is the cheaper choice.
3. If B: is the CLI to stop depending on the TUI? That means moving `copy_objects` and `ProfileBackend` into a crate below the CLI, and recording it in a new ADR.
4. The order with the backup and export plan in `docs/ROADMAP.md`: should the backup and export commands land before the split (they then go into `bin/anyherd`) or after it (they go into `crates/cli`)?

## Phases (for options B or D)

### Phase 0: Preconditions

1. Merge the CI and release work into `main` (ADR-0033). The licence and metadata come from that work. Confirm the licence is MIT before any publish.
2. Check the crate names on crates.io. The check was not run for this roadmap.

### Phase 1: Make the libraries publishable (no behaviour change)

1. Set `publish` per crate in place of the workspace-wide `publish = false`. For option D, `publish = false` stays on `tui` and the binary.
2. Add per-crate metadata (`description`, `repository`, `readme`, `keywords`, `categories`, `rust-version`, MSRV checked with `cargo +<msrv> build`). `license` comes from the merged branch.
3. Give every internal path dependency a version, for example `anyherd-core = { path = "crates/core", version = "0.1.0" }` in `[workspace.dependencies]`. Keep the `path` for local builds.
4. Review the public API of each library. Make only what external users need `pub`. Add `#![warn(missing_docs)]` and document the public items.
5. Exclude the live test code and fixtures from each package (`exclude` in the manifest) if they would ship.
6. In dependency order, run `cargo package --list -p <crate>` and `cargo publish --dry-run -p <crate>`. Do not run a real publish without the user's go-ahead.

### Phase 2: Extract the CLI library (option B only)

Precondition: the CLI no longer depends on `anyherd-tui`. Move `copy_objects` and `ProfileBackend` into a crate that the CLI may use, with a new ADR. Without this, the CLI library pulls in the TUI.

1. Create `crates/cli` (package `anyherd-cli`, library) and add its row to `ALLOWED` in `scripts/check_architecture.py`. Record it in ADR-0001 or a new ADR.
2. Move `list.rs`, `move_cmd.rs` (with `move_cmd/`), `setup/`, `config.rs`, `profiles.rs` and `profile_edit.rs` into it, with their tests.
3. `main.rs` (clap parsing and wiring) stays in `bin/anyherd`, which depends on `anyherd-cli` and `anyherd-tui`.
4. Confirm `anyherd --help` and all flags are unchanged. `docs/user/` needs no change for this step.
5. Update `docs/DESIGN.md` section 2 (the crate tree and the dependency direction) and `docs/MODULES.md` in the same commit. The drift check `scripts/check_modules_map.py` must pass.

### Phase 3: Release mechanics (options B or D)

- Versioning: `0.x`, lockstep across the published crates, with breaking changes allowed between minor versions until the API settles.
- Publish order: `anyherd-core`, `anyherd-backend`, `anyherd-move`, then (B only) `anyherd-tui`, `anyherd-cli`, then `anyherd` (the binary, if it is published).
- A changelog per crate, and an install section in the root `README.md` for crates.io.
- Publishing is outward-facing and cannot be undone. Each `cargo publish` needs the user's explicit go-ahead.

## Critical files

- `Cargo.toml`: workspace `publish = false`, path dependencies without versions.
- `crates/*/Cargo.toml` and `bin/anyherd/Cargo.toml`.
- `bin/anyherd/src/move_cmd.rs` and `profiles.rs`: the calls into `anyherd_tui` that block option B.
- `bin/anyherd/src/main.rs`, `list.rs`, `move_cmd.rs`, `setup/`, `config.rs`, `profiles.rs`, `profile_edit.rs` (move to the CLI crate in option B).
- `scripts/check_architecture.py` (`ALLOWED`) and `docs/adr/0001-workspace-and-layering.md`.
- `docs/DESIGN.md` section 2 (marked [decided]; the change needs a note in the commit message and, per `docs/adr/README.md`, a new record).
- `docs/MODULES.md` and `scripts/check_modules_map.py`.
- `docs/ROADMAP.md`, backup and export plan: its "crates/cli" wording depends on the choice.

## Verification (for the chosen option)

- `cargo build --workspace`
- `cargo test --workspace`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo fmt --all --check`
- `python -I scripts/check_architecture.py` and `python -I scripts/check_modules_map.py`
- `cargo package --list` and `cargo publish --dry-run` for each published crate, in dependency order.
- `cargo tree` for each crate, to confirm no dependency points up the layering.
- Live integration tests are not needed for a packaging change. Run them only when the user asks, as `CLAUDE.md` requires.
