# Anyherd: design

This file describes the system as it is built. It does not record how it got there.

- **Decisions** are in `docs/adr/`. Each section below links the records that govern it.
  The index is `docs/adr/README.md`.
- **Status and plans** are in `docs/ROADMAP.md`: what is built, what is waiting, and what
  has not run live.
- **API facts** are in `docs/API-REFERENCE.md` (every route the code uses, and where the backend
  differs from the spec) and `docs/API-NOTES.md` (live evidence). Every route has an entry in
  the reference (CLAUDE.md rule 6).
- **Open questions** are issues labelled `question` in the GitHub project. Code comments cite them by number and issue.
- Items marked **[verify]** are not confirmed. Do not implement against them until
  `docs/API-NOTES.md` records the answer.
- **Per crate.** The design of each crate is in `crates/<name>/DESIGN.md`. Sections 3 to 7
  below are the crates' parts; their headings stay here, with a link to the file that holds them.
  The split is recorded in ADR-0045.

Sections keep their numbers, so references such as "section 7, step 2" stay valid.

## 1. Goals and non-goals

This section is the scope of the whole project, not of one release. The order of releases
and what each one ships is on the [GitHub milestones](https://github.com/Mikeprod/anyherd/milestones)
(the "Anyherd roadmap" project). The latest published release is 0.2.1. Status of the
shipped work and its open checks is in `docs/ROADMAP.md`. Decisions are in `docs/adr/`.

Goals (the plan: a number in brackets is the release that adds the part not built yet)

- Keyboard-driven browsing of spaces, types and objects in the terminal app, and the same
  answers from the command line (ADR-0006). JSON output and fixed exit codes for scripts (0.5, 0.6, 1.0).
- Filtering and sorting by type, name, space, Bin, properties, tags, statuses and dates,
  with a visible filter bar (ADR-0005; 0.5).
- Multi-select and bulk actions: edit properties, move, and restore or permanently delete
  Bin objects (ADR-0028, ADR-0007). Each bulk run has a dry run first (ADR-0020).
- Create, read, update and delete objects, types, properties, templates and collections,
  with a preview of each change and undo (0.6).
- Move objects between spaces, carrying their dependencies, with a review step before
  anything changes (ADR-0008). The source is archived only after a passing verify, and the
  move is logged (ADR-0016, ADR-0018, ADR-0019).
- Every destructive operation is previewed, logged, backed up, and gated on a passing
  verify (ADR-0017, ADR-0018, ADR-0019). A backup can be restored (0.4).
- Run on Linux (x86-64, musl and ARM), macOS (Intel and Apple silicon) and Windows. All
  three are built for each release and tested in CI (ADR-0033, ADR-0039). Releases carry
  checksums, a software bill of materials and build provenance. The crates are on crates.io.
- Tested without a live Anytype instance in CI. Live tests run by hand, against scratch
  spaces only (ADR-0022, ADR-0038).
- Safe use from AI tools: a plan the user approves before anything is applied (1.1).

Non-goals (not planned; a new decision is needed before any of them is built)

- Real-time sync with the Anytype desktop app.
- Multi-user accounts, and a hosted service that runs anyherd for other people.
- A gRPC backend. The HTTP API is the only backend (ADR-0002).
- The v1 Anytype API. The v2 API is the only one used (ADR-0023).

Planned, not built yet (milestone in brackets)

- Editing object body text from the preview (1.4).
- Duplicate merge and a space health check (1.2).
- Export of spaces, scheduled snapshots, and import from CSV or Markdown (1.3). Waits on
  open questions Q25 to Q27 (issues #181 to #183).
- Restore of objects from a backup file (0.4). Waits on open questions Q18 to Q23 (issues #174 to #179).
  Restoring an archived object from the Bin is built (`R` in the terminal app).
- A second language and themes for the terminal app (1.4). Waits on the language decision.
- Package managers: Homebrew, Scoop and winget (1.0). Versioned documentation (1.0).
- Agent mode: a saved plan that the user approves in anyherd, a skill file, and an MCP
  server (1.1).

## 2. Architecture

The UI never talks to Anytype directly.

```
anyherd/
  crates/
    core/      domain types, filter language, move planner (pure, no IO)
    backend/   Backend trait and the HTTP implementation
    move/      move executor, move log, backup, and the copy run
    cli/       command-line library: list, move, profiles, setup, config (no TUI, ADR-0035)
    tui/       ratatui app: state, update loop, rendering, runtime
  bin/anyherd/ main.rs: the command-line parsing; wires the CLI and the TUI together
  docs/        this design, the decision records, the roadmap, the API reference and notes, user docs
```

Each crate has a `CLAUDE.md` with its rules, a `DESIGN.md` with its part of this design, and a
`MODULES.md` that maps its files. The overview of the map is `docs/MODULES.md`.

Dependencies point one way: `tui -> move -> backend -> core` and `cli -> move -> backend
-> core`. The binary may depend on `cli` and `tui`. `cli` never depends on `tui`
(ADR-0035). `core` depends on no internal crate. The rules are checked by
`scripts/checks/check_architecture.py` (ADR-0001, ADR-0035).

**Backend.** The `Backend` trait and its HTTP implementation are described in
[crates/backend/DESIGN.md](../crates/backend/DESIGN.md).

Errors: `thiserror` in the libraries, `anyhow` in the binary. The TUI library returns
`TuiError` (ADR-0024). Backend errors reach the UI as text, and copy and move errors name
their objects from a lookup (ADR-0031).

Crates in use are the approved list (ADR-0003).

## 3. Domain model

The types are in `anyherd-core`. See [crates/core/DESIGN.md](../crates/core/DESIGN.md), section 3. The records that govern it are ADR-0012, ADR-0014 and ADR-0025. The move planner is in section 3a
of the same file.

## 4. Filter language

The filter language is in `anyherd-core`. See [crates/core/DESIGN.md](../crates/core/DESIGN.md), section 4. The record that governs it is ADR-0005.

## 5. Screens and keybindings

The terminal app's screens and keys are in [crates/tui/DESIGN.md](../crates/tui/DESIGN.md), section 5.
The command line is in [crates/cli/DESIGN.md](../crates/cli/DESIGN.md), section 5. The records that govern them are ADR-0007, ADR-0019, ADR-0021, ADR-0026, ADR-0027, ADR-0028, ADR-0029, ADR-0032 (the screens) and ADR-0006, ADR-0019, ADR-0044 (the command line).

## 6. State and update loop

The Elm-style loop is in [crates/tui/DESIGN.md](../crates/tui/DESIGN.md), section 6. The record that governs it is ADR-0004.

## 7. Move flow

The move flow, its steps and the move log are in [crates/move/DESIGN.md](../crates/move/DESIGN.md), section 7. The records that govern it are ADR-0008, ADR-0009, ADR-0010, ADR-0011, ADR-0012, ADR-0013, ADR-0014, ADR-0015, ADR-0016, ADR-0018, ADR-0019, ADR-0020, ADR-0030 and ADR-0037.

## 8. Safety rules

- Dry run is the default for every bulk action. Showing the plan is not optional.
- No move or delete without a typed confirmation. The command line uses `--confirm N`.
- Source deletion requires a passing verify in the same run (ADR-0018).
- A permanent delete is never the default. It is `P` on the copy screen and `--permanent` on
  the command line.
- A backup is always taken before a move and before a permanent delete. It has no off switch
  (ADR-0017). The backup options will change in releases 0.4 and 0.5 (GitHub milestones).
- The API key is read from `ANYHERD_API_KEY` or a key file, never logged, and redacted in
  `tracing` output (ADR-0020, ADR-0021).
- Integration tests touch only the scratch space named in `ANYHERD_TEST_SPACE` (ADR-0020).

## 9. Configuration

`$XDG_CONFIG_HOME/anyherd/config.toml`. The first run writes the file with every value set.
The folders and variables from before the rename from anyterm are not read (ADR-0040).

At start, Anyherd reads the file in this order (ADR-0050):

1. Read the file as plain TOML and check `version` in `[settings]`. Missing means 1.
2. A newer version stops Anyherd. An older one goes to the migration question; without
   approval, Anyherd stops and the file is unchanged. No older version exists yet.
3. Accept old names and places of a setting, with a warning for each. The first is
   `default_profile` at the top of the file.
4. Fill in a missing `kind` or `api_version` in `[backend]`, with a warning for each.
5. Let profiles inherit from `[backend]`, then stop on a missing `url` or `prod`.
6. Show the warnings: on stderr for a command, in the status bar for the app.

Loading never writes to the file. The version check comes before the typed read, because a
newer file may hold values this release cannot read.

```toml
[settings]
version = 1                   # the file's format; managed by Anyherd
default_profile = "prod"      # used without --profile; unset means [backend]

[backend]
kind = "http"                 # the only backend (ADR-0002)
url = "http://127.0.0.1:31009"
api_version = "2025-11-08"    # the spec version; sent on every request and kept as required on the routes tested live (API-NOTES, 2026-12-06); v1 is not supported (ADR-0023)
key_file = "~/.config/anyherd/key"

[profiles.test]
url = "http://127.0.0.1:31012"
key_file = "~/.config/anyherd/key_test"   # default: key_<name> next to config.toml

[profiles.prod]
url = "http://127.0.0.1:31009"
prod = true                   # switching to it asks for its name
```

Key resolution: `ANYHERD_API_KEY` (default profile only), then the profile's key file, then
first-run pairing when stdin is a terminal (ADR-0021). Each start asks Anytype for the permission of each profile with a key, and the config keeps the answer (ADR-0051, ADR-0052). A profile takes `url`, `kind`,
`api_version` and `prod` from `[backend]` unless it sets them. `key_file` is never inherited.

## 10. Testing strategy

| Layer | Tool | What |
|---|---|---|
| filter parser | unit, table tests | valid and invalid strings |
| planner | unit with an in-memory graph | cycles, already-in-target, decisions, re-plan |
| executor | unit with `FakeBackend` | ordering, idempotence, failure stops, verify gate |
| HTTP backend | request building, parsing, local test server | request shape, error mapping |
| TUI | `update` unit tests, `insta` snapshots | keys, focus, selection, wizard screens |
| end to end | scratch space, `#[ignore]` tests | a real move round trip |

Local checks are `scripts/check.ps1` (Windows PowerShell) and `scripts/check.sh`
(bash or zsh on Linux and macOS). They run the same steps in the same order, which the
`check scripts match` step verifies. The steps are listed by the scripts themselves:
`--list` prints them, and `--only` or `--skip` run part of them. The steps include clippy with
`-D warnings` on all targets (ADR-0036), the test suite, the layering check, the decision-record
check (ADR-0022), and the link and anchor check of every Markdown file (ADR-0034). CI runs every
step that needs no compiler on each pull request (ADR-0046). The wording of the hard rules is
locked in `docs/hard-rules.lock.json`, and a change to a rule needs an explicit update (ADR-0047). The live `#[ignore]` tests run only
on request, against the scratch spaces (`docs/LIVE-TESTS.md`), which are found by name (ADR-0038,
ADR-0041).

CI (`.github/workflows/ci.yml`) runs the local checks on every pull request and on `main`; the test job runs on Linux, Windows and macOS. Release (`.github/workflows/release.yml`) reruns CI on the tagged commit and then publishes the GitHub Release and the crates (ADR-0039), and the crates use trusted publishing (ADR-0049). The release profile in `Cargo.toml` strips symbols and uses thin LTO for every shipped binary (ADR-0043). Each nightly build gets its own tag (ADR-0042).

The scripts and the workflow files have their own linters: ruff for the Python scripts, shellcheck and shfmt for the shell scripts, PSScriptAnalyzer for the PowerShell scripts, and actionlint for the workflows. The workflow lint blocks a pull request. The script lint reports its findings in the job summary and never blocks (ADR-0048).
