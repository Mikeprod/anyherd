# Anyherd roadmap

This file is the plan and its status. It says what is done, what is waiting, and what
has not run live yet. It does not decide anything: decisions are in `docs/adr/`, and the
design is in `docs/DESIGN.md`.

## How to run a status check

1. Read the milestone table and the open items below. Check each status against the code
   (`git log`, the tests) and against the routes in `docs/API-REFERENCE.md` and the live notes in `docs/API-NOTES.md`.
2. Change a status only when the evidence changed. A status is one of the values in the
   table below. "Done" means built and its checks pass. "Closed" means the milestone is
   finished as far as its own decisions go, and its remaining work sits in another row.
3. Append one entry to the bottom of `docs/STATUS-LOG.md`, headed `### Status check YYYY-MM-DD`.
   Never edit or delete an earlier entry. A later check that corrects one says so in its
   own entry.
4. Run `python -I scripts/check_adr.py`. It checks the status values and the log order.
5. If a status check finds a decision that changed, write an ADR (`docs/adr/TEMPLATE.md`)
   and link it from the roadmap entry. Do not change the decision in this file.

Status values for milestones: `Done`, `Closed`, `In progress`, `Not started`, `Blocked`.

## Milestones

The initial items, M0 to M9. **V1** delivers the goals in `docs/DESIGN.md` section 1: browse,
filter, select, bulk-edit, and move objects between spaces, with review, verify, the move log,
and the source deleted only after a passing verify (ADR-0023). V1 ends with M7. Later work is
under "After V1".

| ID | Milestone | Status | Notes | Design |
|---|---|---|---|---|
| M0 | API spike: endpoints, link storage, ID behaviour | Done | Endpoints, link storage and ID behaviour confirmed in `docs/API-NOTES.md`; routes in `docs/API-REFERENCE.md` | — |
| M1 | Read-only TUI | Done | Spaces, Types, Objects, Markdown preview, first-run pairing | 2, 9 |
| M2 | Filtering and selection | Done | Filter parser and bar; multi-select; `f` writes into the bar | 4, ADR-0005 |
| M3 | Bulk property edit | Done | `e` and `g`; preview; typed count; verified live for the confirmed formats | ADR-0028 |
| M4 | Planner | Done | `core::plan` pure, with tests; review screen shows the plan | ADR-0008 |
| M5 | Executor on a scratch space: copy, links, verify, log | Closed | Copy, link rewrite, verify, log; live runs passed 2026-12-07. Its own decisions are closed; the delete step is M6 | ADR-0011, 0012, 0018 |
| M5B | Body links and recovery of unfinished copies | Closed | Body links built 2026-12-10; recovery built 2026-12-11, its three live cases passed that day (ADR-0016). Mentions and body links to one target added 2026-12-13 (ADR-0012). All these live tests passed in the 2026-12-20 full run (`docs/LIVE-TESTS.md`) | ADR-0012, 0016 |
| M6 | Source deletion as the move action, and the log viewer | Closed | Delete as the move action merged into `main` 2026-12-12. Delete step, Bin permanent delete and log reading passed live 2026-12-20. Log viewer screen check confirmed by hand 2026-12-20 | ADR-0019 |
| M7 | Polish (V1): help overlay, errors, performance on large spaces | Closed | Built: pagination, preview delay, Bin pane, labels, notices, default confirmation, template diff, narrow status bar. Remaining checks sit in the V1 list | ADR-0007, 0024, 0025, 0026, 0031, 0032 |
| M8 | Create objects | Not started | After V1. Needs `POST .../objects` confirmed in a live run | — |
| M9 | Create properties | Not started | After M8. Needs a spike first; changes a type's definition | — |
| V1 | First release | In progress | Ends with M7. Open items below must close first | ADR-0023 |

## V1: open items

These must close before V1 is released. Each row names where its decision lives.

| Item | Status | Notes |
|---|---|---|
| Live run of the delete step | Done | `live_delete` and TUI `permanent_live` passed 2026-12-20 (ADR-0019) |
| Live run of the Bin permanent delete | Done | Bin backup and delete for good passed live 2026-12-20 (`live_bin`, `bin_actions_live`) (ADR-0007, ADR-0017) |
| Live run of the content verify | Done | Ran 2026-12-20: `live_verify` passed (1 of 1) on the scratch spaces; both copies swept. Values and body compare, built 2026-12-12 (ADR-0018) |
| Log viewer on a live log | Done | Reading ran 2026-12-20: `a_live_move_log_is_listed_and_read_back_by_the_viewer` passed. Screen check confirmed by hand 2026-12-20 (ADR-0019) |
| Structured backend errors | Done | Copy and move errors name objects from a lookup, with no id text (ADR-0031). Backend errors stay text: none names an object |
| Help overlay lists every key | Done | Rechecked against `keys.rs` 2026-12-20; the Bin `r` two-press note added in `d729b48` |
| Ctrl+Q inside modal screens | Done | Decided 2026-12-20: no quit inside a modal (ADR-0029); unit test added; screen check confirmed by hand 2026-12-20 |
| Copy screen confirm names the action | Done | Decided 2026-12-20: the prompt says move, move for good or copy (ADR-0030); unit tests added; screen check confirmed by hand 2026-12-20 |
| Status bar on a narrow window | Done | Decided 2026-12-20: the object count stays on the right and the actions shorten (ADR-0032). Screen check confirmed by hand 2026-12-20 |
| Large-space paging check | Done | Passed 2026-12-20 with 101 objects (143 s): first page 38 ms; paged walk 2 pages, 154 ms; one-go read 151 ms; all made objects removed. Earlier run failed in cleanup on one connection error; permanent deletes now retry (`crates/backend/tests/live_paging.rs`) |
| Loading and refused `a` on screen | Done | Refused `a` and its notice, and select-all after loading, confirmed on screen 2026-12-20. The `(loading more)` status is not checked by hand (the loading window is about 150 ms); it is covered by `status_tests.rs` |
| Mixed selection move run | Done | Run by hand 2026-12-20. One task and one file, selected together and moved to the target scratch space in one run: both copied, and the copy screen counts add up |
| Move log of a run | Done | Checked 2026-12-20 on `1797793971-lj6qsa-to-stoaya.jsonl`: `plan` first, `copy_intent` and `copy` for the file and the task, `verify` with `"passed":true`. The file's copy id and the task's copy id are both in `stoaya` |
| Branch merge | Done | The CI and release work merged into `main` (2026-12-20), the last change before the v1 release (ADR-0033). Its conflicts in `.gitattributes`, `CLAUDE.md`, `README.md` and `docs/DESIGN.md` were resolved in that merge. Merged work branches were deleted (2026-12-20) |
| Crate responsibilities: CLI split | Done | Phase 2 of `docs/SPLIT-ROADMAP.md`, merged into `main` by fast-forward. The command line is in `crates/cli` and does not depend on the TUI (ADR-0035). `cargo tree -p anyherd-cli` lists no `ratatui` or `crossterm`. Live CLI tests passed 2026-12-20 |

## Verification debt

Built, but not run against a live instance. Each row is a live test or check that exists
and has not passed on the scratch spaces yet.

| Check | Where | Status |
|---|---|---|
| Delete step, full move with delete | `crates/move/tests/live_delete.rs` | Passed 2026-12-20 |
| Bin permanent delete with backup | `crates/move/tests/live_bin.rs`, `bin_actions_live` | Passed 2026-12-20 |
| Reading an archived file or an archived object's node | API-NOTES, "Bin" | Not checked |
| Content verify on a live move | `crates/move/tests/live_verify.rs`, `crates/move/src/exec/tests/verify_content_tests.rs` | Passed 2026-12-20 |
| Body link kept as a text link in a full move (`Reference` on a body `link` block) | ADR-0012; `docs/user/move.md` | Not run live. The markdown write is confirmed live; the whole move is not |
| Bin restore log (`R`) | Bin view; restore writes its log to the moves folder | Built, not run live. Nothing is restored if the log cannot be written |
| Scratch-space fixtures after the 2026-12-19 manual run | `scripts/live-fixtures.ps1` (or `.sh`), `docs/LIVE-TESTS.md` | Open. The app's empty-Bin on 2026-12-19 removed `anyterm-fixture-bin-target` from `lj6qsa`, and other objects not made by the checks. Re-run the fixtures script before the next live run, and record a start count of both spaces |
| Email and phone property writes | ADR-0028 | Formats not in the scratch space |
| Preview on a space of several hundred objects | ADR-0026 | Checked by hand on 2026-12-19, reported by the user. The list paging at 500 objects passed on 2026-12-20 |

## After V1

Not blocking V1. Each row is a later release or a spike.

| Item | Status | Notes | Design |
|---|---|---|---|
| Rollback | Not started | Deletes the copies listed in the log. Not built (ADR-0019) | 7 |
| Preview cache for other-space probes | Not started | Per session; accepted until needed (ADR-0026) | 5 |
| v1 API support | Not started | Only if a user asks. Needs a live v1 check first (ADR-0023). History in `docs/API-NOTES.md` | — |
| v1 endpoint field check | Not started | Docs-only check against the v1 reference | — |
| Rate limit on Anytype 0.58.0 or later | Not started | Re-test the write pacing (`crates/backend/tests/live_rate_limit.rs`) on the app version in use. Anytype 0.58.0 changed the limit (user report). Decide whether `pacing.rs` stays. Record the app version in `docs/API-NOTES.md` | — |
| Bookmark blocks | Not started | Needs a spike: a bookmark across spaces | 7 |
| Named icons, image icons and colours | Not started | Colour write and image route need a spike (ADR-0013) | 7 |
| Package managers: Homebrew tap, Scoop bucket, winget | Not started | Decided 2026-12-21: after V1. Needs the tap and bucket repositories, their tokens, a winget manifest submitted once by hand, and a job that renders the manifests from `SHA256SUMS.txt` (ADR-0039) | 1 |
| Icons on collections, files, queries and templates | Not started | Each has its own copy path | 7 |
| Icon lost on a failed write | Not started | Adopt path does not write the icon again (ADR-0016) | 7 |
| Add the selection to a collection | Not started | A key that adds the selected objects to a collection. Planned for 0.6, with the collection routes | — |
| Themes | Not started | Nice to have. Planned for 1.4, with the language setting | — |
| Rename objects | Not started | Spike first: a name write route is not recorded | — |
| Type colours | Not started | Needs a design decision: per space or global | — |
| Space members view | Not started | Spike first: the members route is not checked live | — |
| Clickable mentions in the preview | Not started | Keyboard first, mouse second | — |
| Filter on labels (`name:` for nameless objects) | Not started | ADR-0025 | 4 |
| Filter terms `tag` and `status` | Not started | Parse today, rejected by the bar until the API location is confirmed (ADR-0005) | 4 |
| Verify of a body with mentions | Not started | Verify does not compare the body of an object that has mentions, since the mentions read back in a different form. Name, type and property values are still compared | 7 |
| Planning: show dependency reasons in the review | Not started | The reason is recorded in the data (ADR-0008) | 7 |
| Email and phone property writes | Not started | Decided 2026-12-20: after V1. The formats are not in the scratch space (ADR-0028) | 5 |
| gRPC backend | Not started | Optional. Only if the HTTP API cannot keep what a move needs (ADR-0002) | 2 |
| Backup CLI: `backups list`, `show`, `check` | Not started | Read-only, no key needed. Phase 1 of the backup plan below | 8 |
| Restore from a backup | Not started | Ask first: five decisions, listed in the backup plan. Writes to Anytype | 8 |
| Export of spaces to Markdown and JSON | Not started | Ask first: three decisions, and a spike. Read-only, writes only to a folder the user names | 8 |
| Versioned documentation site | Not started | GitHub Pages holds one site per deploy. Option chosen: build each release tag into its own folder (`/v0.2.0/`) in the same Pages artifact, keep `main` at its own path and point `/` at the latest release. Needs `build_docs_site.py` to take a ref and a folder, a tag trigger in `docs.yml`, a version index page, and a check of the 1 GB Pages size limit. Updates `docs/RELEASE.md` ("Documentation site") | — |

## Backup and export plan (after V1)

The steps marked **ask** need the user's answers before their phase starts. Nothing here is built.

### Context

Each move and each permanent Bin delete writes a backup before it touches a source, and
nothing can be turned off (DESIGN.md section 8). The code is in `crates/move/src/backup.rs`:
`backup_dir`, `backup_path`, `bin_backup_path`, `write_entries` and `check` (the read-back
check), under `<data>/anyherd/backups/`.

The CLI uses it only indirectly:

- `anyherd move` prints `Backup: <path>` (`bin/anyherd/src/move_cmd.rs`, around L201). That is the only backup output.
- There is no CLI command to list, check, read or restore a backup.
- `docs/user/move.md` says for `--permanent`: "Anyherd has no command to restore from it yet."
  The TUI Bin view (`R`) restores only from the Bin, not from a backup file.
- The `--permanent` help text (`bin/anyherd/src/main.rs`, around L68) says "Nothing is left to
  restore". That holds only for Anytype; the backup file is then the one remaining copy.

So a user who runs `move --permanent` has a file they cannot inspect or use from the CLI.

### Phase 1: read-only backup commands (no backend, no key)

Goal: see and verify backups from the command line. These commands read files only.

1. `anyherd backups list`: one line per file in the backups folder, with its start time, source,
   target (or `bin-delete` for a Bin backup), object count, and whether it passes `backup::check`.
2. `anyherd backups show <file>`: the header, the object list (name and id, not the bytes) and
   the file sizes. `<file>` is a path or a name in the backups folder.
3. `anyherd backups check <file>`: run `backup::check` and report. Exit 0 when it passes, non-zero otherwise.
4. Add a `backups` subcommand to `bin/anyherd/src/main.rs`, with the helpers in a `backup_cmd`
   module. If the CLI split (`docs/SPLIT-ROADMAP.md`, phase 2) is done first, the module goes in `crates/cli`.
5. Expose what the commands need from `anyherd_move::backup` (for example a function that lists
   the folder and reads a header). Keep it IO-free where possible; file reads stay in the move crate.

Notes:
- The folder comes from `anyherd_move::backup::backup_dir` and honours `XDG_DATA_HOME`, as the move log does.
- Plain text output, as the other commands print. **Ask:** whether `--json` is wanted for scripts.
  It is not in the design, so do not add it without a decision.

### Phase 2: restore from a backup (**ask first**)

Goal: recreate the originals from a backup file. It writes to Anytype, so it needs a design
decision before any code. Rollback was dropped and is not built (ADR-0019; DESIGN.md section 7).
Restore is a new decision and gets its own ADR.

Questions the user must answer first:

1. **Scope.** Only `--permanent` backups (the only copy left), or also move backups whose
   originals are in the source Bin (`R` in the TUI already covers those)?
2. **IDs.** Anytype gives a new id on create (ADR-0011, `docs/OPEN-QUESTIONS.md` question 1), so a
   restored object is a new object. Links from other objects to the originals are not rewritten
   back. Is that acceptable, and should restore report the old-to-new id map?
3. **Target.** The source space recorded in the header, or a space chosen with `--to`?
4. **Confirmation.** As in `move`: dry run by default, `--confirm N` with the number of objects,
   and a refusal to run on a backup that fails `check`. Confirm this is the rule.
5. **Duplicates.** If an object with the same name and type exists in the target: skip, create
   anyway, or stop? The move's duplicate rule (`find_duplicates`) is a candidate.

Build order once answered:

1. Planner for restore in `anyherd-move` (pure: backup records in, a plan out), unit tests first.
2. Executor that creates each object from the backup, writes its own log (a `restore` record kind,
   in the move log's JSON-lines style), and checks each created object.
3. `anyherd restore <file> [--to <space>] [--confirm N]`. Dry run is the default, as in `move`:
   `--dry-run` prints the plan and writes nothing, and a run without a matching `--confirm N` also
   prints the plan and stops.
4. Bin-delete backups (`*-bin-delete.jsonl`, target `null`) need their own rule, since the move
   check refuses them. The user decides whether `restore` accepts them.

### Phase 2B: export of spaces (**ask first**)

Goal: a read-only command that saves the content of one or more spaces to a folder the user
chooses, so the data can be kept or read outside Anytype. It writes nothing to Anytype, so it
needs no `--confirm`, and it never writes into the data folder by default.

What Anytype offers (checked 2026-12-12):

- **Desktop app:** export works per selection (objects, a view, a collection or a channel), not per
  space. Formats: Markdown, Any-Block, PDF, HTML. Checkboxes: include linked objects, files,
  archived objects. Chats and discussions cannot be exported.
- **Markdown export loses data:** relations and object types are dropped and bookmark URLs are
  missing, per community reports.
- **Developer API:** only a single-object Markdown export, `GET /spaces/:space_id/objects/:object_id/:format`,
  in the 2025-03-17 reference. The 2025-11-08 reference, the version `docs/API-REFERENCE.md` requires,
  lists no export section.
- **Third party:** `anyback` exports whole spaces or selected objects as `.zip`. It is not official,
  and its layout is not documented.

What it means for Anyherd:

- A lossless export must read the block tree and keep mention and link ids, as the copy path does.
  `?format=md` loses mention ids (`docs/API-NOTES.md`, "Mentions, live").
- Protobuf and Any-Block need the middleware or a verified schema, so they are not in v1 of this plan.
- The single-object export route is in an older API version. CLAUDE.md rule 6 allows it only after a
  spike records it in `docs/API-NOTES.md` against `2025-11-08`.

Proposed design (for the user to confirm):

1. **Command:** `anyherd export --space <name-or-id> [--space ...] --out <dir>`. `--out` is required.
   `--all-spaces` exports every space, one folder per space.
2. **Layout:** `<out>/<space-name>/` with one Markdown file per object (`<object-name>--<id>.md`), a
   `files/` folder when `--include-files` is set, and a `manifest.json` per space listing each
   object's id, type key, name, property values and file. Non-Markdown content is kept in the
   manifest, so Anyherd can read it back.
3. **Scope flags**, named after Anytype's checkboxes: `--include-archived`, `--include-files`,
   `--include-linked` (off by default). Chats are never exported.
4. **Formats:** Markdown and `manifest.json` in v1. No zip in v1; `--zip` can come later.
5. **Safety:** export reads only. It refuses an `--out` inside a data folder used by move logs or
   backups, or a non-empty `--out`, unless `--overwrite` is given. A failed object is listed, and the
   run exits non-zero. It never deletes anything.
6. **Report:** counts per space, skipped objects with reasons, the output path, and
   `<out>/export-report.json`.

Open questions for the user:

1. **Compatibility target.** (a) Markdown and JSON that other tools read, with Anyherd reading its own
   export back, or (b) a file Anytype's Import can read (Any-Block or Protobuf)? This plan does (a).
   (b) needs the middleware or a verified schema, and a spike first.
2. **Multiple spaces.** One folder per space (proposed), or one archive per space?
3. **Files.** Included by default, or only with `--include-files`?

Build order:

1. Spike: confirm the reads the export needs (block tree with mention ids, property values, file
   download per type). Record in `docs/API-NOTES.md`.
2. Pure part (object-to-Markdown, manifest writer) with unit tests first. No IO in the pure functions.
3. Executor: reads each selected space through `Backend`, writes files, checks each file's size,
   writes `export-report.json`.
4. `anyherd export` in `bin/anyherd` (or `crates/cli` after the split).
5. Tests: unit tests with the fake backend and temporary folders; one `#[ignore]` live export of
   a scratch space, gated by `ANYHERD_TEST_SPACE`.
6. Docs: `docs/user/cli.md` and a new `docs/user/export.md`, with flags, layout and limits taken from
   `anyherd export --help`. Say plainly that Markdown drops relations and types unless the manifest holds them.

### Phase 3: tests

- Unit tests with the fake backend in `crates/move` for the restore planner and executor.
- CLI tests in `bin/anyherd/src/backup_cmd/tests.rs` for `list`, `show` and `check`, using temporary
  folders under `XDG_DATA_HOME`. Never the user's real data folder.
- One `#[ignore]` live test for `restore`, against the scratch space only, gated by `ANYHERD_TEST_SPACE`.
  Follow `docs/LIVE-TESTS.md`. Run it only when the user asks.

### Phase 4: documentation

When a phase is built and its tests pass, the same change updates:

- `docs/user/cli.md`: the `backups` subcommands, and `restore` after phase 2, with flags and exit codes.
- `docs/user/move.md`: remove "Anyherd has no command to restore from it yet" once `restore` exists.
  Fix "Where the logs and backups are" if the folder rules change.
- `docs/user/glossary.md` and `docs/user/troubleshooting.md` for new messages or paths.
- `docs/adr/`: one record per restore or export decision, from `docs/adr/TEMPLATE.md`. `docs/DESIGN.md`
  where it describes the change. The status here. `docs/OPEN-QUESTIONS.md` rows set to their outcome.
- `docs/MODULES.md`: `scripts/check_modules_map.py` must pass.
- `scripts/check_links.py` on `docs/user/`.

### Backup and export verification

- `cargo build --workspace`, `cargo test --workspace`, `cargo clippy --workspace -- -D warnings`,
  `cargo fmt --all --check`, `python -I scripts/check_modules_map.py`.
- Manual, on scratch spaces and a temporary `XDG_DATA_HOME`: run a real move between scratch spaces,
  then `anyherd backups list`, `show` and `check`. A `--dry-run` writes no backup. After phase 2,
  restore the backup into a scratch space and compare names and bodies.

### Order and dependencies

- Phase 1 waits for the CLI split (`docs/SPLIT-ROADMAP.md`, phase 2). The split is part of V1 and comes first, so the new commands go in `crates/cli`, not `bin/anyherd`.
- Phase 1 needs no other answers.
- Phase 2 waits for the five restore answers.
- Phase 2B waits for its three answers and its spike. The spike is read-only, so it can run once answered.

## Proposed release vision

**Proposal only. Nothing here is decided.** Versions and order need the user's approval. Each scope
change that makes a decision needs its own ADR. The "v1 API support" row above is the Anytype API
version, not an Anyherd release.

| Release | Scope | Gate |
|---|---|---|
| **1.0** (V1) | M7 closed. Close the V1 open items: the mixed selection move run, the move log check, the CI and release merge (ADR-0033). Separate the crate responsibilities: the CLI split and the TUI decoupling it needs (`docs/SPLIT-ROADMAP.md`, phase 2) | All V1 open items Done; `cargo tree -p anyherd-cli` lists no `ratatui` or `crossterm` |
| **1.0.x** (fixes) | Icon lost on a failed write (ADR-0016). Verify of a body with mentions (its own row, currently after V1). Live runs still owed: the body link `Reference` in a full move, the Bin restore log, reading an archived object. Re-run the scratch-space fixtures before them | Each fix has a test and a live run where the debt table names one |
| **1.1** (backups, read-only) | Backup Phase 1: `backups list`, `show`, `check`, in `crates/cli` | The CLI split is done (in 1.0) |
| **1.2** (restore) | Backup Phase 2 and its Bin-backup rule | The five restore answers, and a restore ADR |
| **1.3** (export) | Export phase 2B | The three export answers and the spike recorded in `docs/API-NOTES.md` |
| **1.4** (create) | M8 create objects, then M9 create properties | `POST .../objects` confirmed in a live run (M8); a spike first for M9 |
| **1.5** (polish, object features) | Clickable mentions, rename objects, dependency reasons in the review, filter terms `tag` and `status`, icons on collections, files, queries and templates, preview cache | Each item's own spike or decision (rows above) |
| **Later, not scheduled** | Named, image and colour icons; type colours; space members view; email and phone property writes; bookmark blocks | Spikes or a user decision, as each row says |
| **Not planned** | Rollback (ADR-0019: not built); gRPC backend (only if the HTTP API fails, ADR-0002); v1 API support | Reopen only by a new ADR or a user request |

Why this order: the fixes first, because they close live-test debt and a verify gap in code that
already ships. The crate split is part of V1, because the backup commands go in its new CLI crate.
Backups next, because the data already exists and read-only commands need no answers. Restore before export, because the restore data is the only copy for a `--permanent`
move. Create (M8, M9) after that, since it writes new objects and needs a live confirmation first.
The user can reorder 1.2 to 1.4 without changing any other row.
