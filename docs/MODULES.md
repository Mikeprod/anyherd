# Module map

A reference for finding code quickly. It lists where each piece lives and what it does. The design rules and decisions are in `docs/DESIGN.md`; this file only says where things are. Keep it current when a module is added, moved or renamed. To check it, run `python -I scripts/checks/check_modules_map.py`. It exits 1 if a named path no longer exists or a source file is not named. Test files are covered by the `*/tests/*.rs` rows, so the check does not flag a new test file, only a new source module.

Line counts are approximate and show the size of each file, so a large file is easy to spot.

## Crate layout and dependency direction

```
bin/anyherd  ->  cli  ->  move  ->  backend  ->  core
bin/anyherd  ->  tui  ->  move  ->  backend  ->  core
```

`cli` (`crates/cli`) is the command-line library. It never depends on `tui` (ADR-0035).

A crate may only depend on crates to its right. `core` has no IO and no backend types. `tui` is pure except in `runtime`.

Each crate root is `lib.rs`, except `bin/anyherd`, whose root is `main.rs`. A file such as `copy_flow.rs` that has its children in a `copy_flow/` directory is a module root: its children are listed under it.

## Where to start

| If you want to... | Look in |
|---|---|
| Change a key binding | `crates/tui/src/update/keys.rs`, and the flow file for that screen |
| Change what the screen looks like | `crates/tui/src/render/` (one file per pane or screen) |
| Change the state a screen holds | `crates/tui/src/state.rs` |
| Change the filter syntax (`type:`, `tag:`, ...) | `crates/core/src/filter/` |
| Change how a move is planned | `crates/core/src/plan/` (walk and graph), `crates/move/src/input/plan.rs` |
| Change how a move is executed or what it writes | `crates/move/src/exec/` |
| Change how a body link or mention is rewritten | `crates/core/src/body_link.rs`, `crates/core/src/mention.rs`, `crates/move/src/exec/links.rs` |
| Change how a property value is parsed or formatted | `crates/core/src/props/` |
| Change how a type is compared before a move | `crates/core/src/schema/`, `crates/backend/src/schema_steps.rs` |
| Change an HTTP call to the Anytype API | `crates/backend/src/http/` (by kind of call) |
| Change a JSON shape from the API | `crates/backend/src/dto.rs` |
| Change the move log format | `crates/move/src/log.rs` |
| Change the backup taken before a move | `crates/move/src/backup.rs` |
| Change config, key storage or pairing | `crates/cli/src/config.rs`, `crates/cli/src/setup/`, `crates/backend/src/pairing.rs` |
| Change profiles, or how the TUI switches between them | `crates/cli/src/config.rs` (`select`), `crates/cli/src/profiles.rs`, `crates/tui/src/profile_flow.rs`, `crates/tui/src/runtime/switch.rs` |
| Change the terminal event loop or what runs side effects | `crates/tui/src/runtime/` |

## Pure core (`crates/core`)

No IO. Safe to test without a backend.

| Module | Purpose |
|---|---|
| `lib.rs` | Domain types: ids, spaces, objects, properties. |
| `filter.rs` | Filter language. Parses `key:value` terms and matches objects. |
| `filter/types.rs` | `Filter`, `Term`, `Key`, `Op`, `FilterError`. |
| `filter/parse.rs` | Turns the typed string into terms. |
| `filter/matching.rs` | Checks an object against a filter. |
| `plan.rs` | Move planner entry points: `plan`, `hold_out`. |
| `plan/types.rs` | `Node`, `Request`, `Decision`, `Via`, `Plan`. |
| `plan/graph.rs` | The graph of objects read so far. |
| `plan/walk.rs` | Walks dependencies and decides what each object does. |
| `schema.rs` | Type comparison for a move (step 0). |
| `schema/types.rs` | Property definitions and type shapes. |
| `schema/builtin.rs` | Maps a source built-in key (camel case) to the target's key. |
| `schema/check.rs` | Says whether a target type matches the source. |
| `schema/steps.rs` | The creations needed to make the target match. |
| `props.rs` | Property edits: pick a property, type a value. |
| `props/value.rs` | Value parsing. |
| `props/formats.rs` | Which formats a property accepts, and how they show. |
| `props/plan.rs` | Plans a property write. |
| `body_link.rs` | Body links: `link` blocks in a note's markdown. Placement of unseen links, and the public functions. |
| `body_link/markup.rs` | The `<link>` markup: marking, resolving, the plain text of a block, and the comparable body. Pure. |
| `body_link/notes.rs` | The notes after a link: mention, link block, Bin and gone. Pure. |
| `mention.rs` | Mentions: object references written in text. |
| `snippet.rs` | A short label for an object with no name, from its body. |
| `filter/tests/` | Filter parse, type-term and match tests. |
| `plan/tests/` | Planner tests: dependencies, decisions, policy. |
| `schema/tests/` | Type check and step tests. |
| `*/tests.rs` | Test roots: one per module that has tests. |

## Backend (`crates/backend`)

The only crate that talks to the Anytype HTTP API.

| Module | Purpose |
|---|---|
| `lib.rs` | The `Backend` trait the rest of the code uses, and `QueryDefinition`. |
| `auth.rs` | The `ApiKey` type. Redacted in `Debug`; never log the value. |
| `error.rs` | `BackendError` and `Result`. |
| `dto.rs` | Wire types for the read endpoints. Unknown fields are ignored. |
| `dto/tests.rs`, `dto/type_definition_tests.rs`, `dto/warning_tests.rs` | Tests for the wire types. The type test reads a saved fixture. |
| `http.rs` | `HttpBackend` struct and shared helpers. |
| `http/backend.rs` | The `Backend` trait implementation. Each method forwards to a module below. |
| `http/transport.rs` | Request building, sending, and response handling. |
| `http/reads.rs` | Read calls: spaces, objects, types, properties. |
| `http/writes.rs` | Write calls: create, set properties, archive. |
| `http/catalog.rs` | Calls for types, properties, templates. |
| `http/collections.rs` | Collection and query calls. |
| `http/files.rs` | File download and upload. |
| `http/pacing.rs` | Keeps one client under the local API request limit: a burst, then a steady rate; retry waits. |
| `links.rs` | Outgoing links of one object, for the planner. |
| `schema_steps.rs` | Applies the type and property creations from step 0. |
| `query.rs` | The `QueryDefinition` type, used to create queries. |
| `pairing.rs` | First-run pairing with the Anytype app. |
| `test_server.rs` | A tiny HTTP server for tests. It checks the exact requests made. |
| `tests.rs` | Backend-level tests. |
| `crates/backend/tests/common/mod.rs` | Helper shared by the live tests: `skip_unless_set`, which skips a test whose variables are unset. |
| `crates/backend/tests/live*.rs` | Live, ignored tests. Need a running Anytype and `ANYHERD_TEST_SPACE`. |
| `crates/backend/examples/write_burst.rs` | Write-burst benchmark for the local API's write limit. A manual tool, not a test: `cargo run -p anyherd-backend --example write_burst`. |
| `http/tests/` | Tests for the HTTP calls, one file per kind of call. |
| `*/tests.rs` | Test roots: one per module that has tests. |

Tests under `http/tests/` are grouped by the kind of call they check. The live tests under `crates/backend/tests/` do not run by default.

## Move (`crates/move`)

Plans the input for, copies, and logs a move. Depends on `backend` and `core`.

| Module | Purpose |
|---|---|
| `lib.rs` | Public surface of the crate. |
| `input.rs` | Reads what a move needs from the source space. |
| `input/plan.rs` | Builds the plan from the read data. Also `add_members`, `links_of`, `vias_of`. |
| `input/source.rs` | Reads the source objects and their copyable data. |
| `exec.rs` | Executes a move for ordinary objects (steps 4, 7, 8). |
| `exec/copy.rs` | Creates a copy of one object. |
| `exec/template_copy.rs` | Copies a template: creates it, or reuses an identical one in the target. |
| `exec/duplicates.rs` | Finds existing copies in the target, so a rerun reuses them. |
| `exec/links.rs` | Rewrites links and mentions to point at copies. |
| `exec/markdown_copy.rs` | Copies a note's body as blocks (`copy_blocks`), and gives the markdown the reuse check compares (`copy_markdown`). |
| `exec/order.rs` | The order in which objects are copied. |
| `exec/template_copy.rs` | Copies templates in a move, following the template rules in open question 12, GitHub issue #168 (ADR-0014, ADR-0015). |
| `exec/delete.rs` | Source deletion (step 9, M6): archives the originals into the source Bin after verify, keeps any that an outside object still links to. Called only through `run_and_delete`. |
| `exec/recover.rs` | Recovers copies a crashed run started and did not log: adopts the one matching object, copies again when none matches, stops on two or more. |
| `exec/checks.rs` | Checks that must pass before any delete. |
| `exec/verify.rs` | Confirms a copy matches its source. A delete needs a passing verify. |
| `exec/lookup.rs` | Looks up ids of copies already made. |
| `exec/journal.rs` | Writes the move journal entries. |
| `exec/types.rs` | Types used by the executor. |
| `collection_copy.rs` | Copies collections after their items (step 5). |
| `collection_copy/copying.rs`, `collection_copy/checking.rs` | Copy and check of a collection's items. |
| `file_copy.rs` | Copies file objects by download and upload (step 3). |
| `query_copy.rs` | Copies queries (step 6). |
| `collection_copy/tests/` | Collection copy and verify tests, with a fake backend. |
| `exec/tests/` | Executor tests: block copy (`exec/tests/block_copy_tests.rs`), journal, duplicates, links, mentions, body links, recovery (`exec/tests/recover_tests.rs`), deletion (`exec/tests/delete_tests.rs`), backup order and file download (`exec/tests/backup_tests.rs`), refusals before any write (`exec/tests/refusal_tests.rs`), planner reads of link targets (`exec/tests/plan_read_tests.rs`). Fake backend in `exec/tests/fake_backend.rs`. |
| `log.rs` | The move log: record format, file names, readers. |
| `backup.rs` | The backup taken before a move: format, file bytes, read-back check, and the async `write` that downloads file bytes. |
| `backup/tests.rs` | Backup format, read-back failure and file size tests. |
| `copy_run.rs` | Runs the copy of a move: reads the sources, takes the backup, writes the move log and copies the objects. Used by the TUI and `anyherd move`. Holds the error text of a copy (`exec_text`) and `ObjectNames`. |
| `copy_run.rs` tests (`discard_tests`, `name_tests`) | Tests for the copy run's error text and for removing a refused run's log. In the same file. |
| `crates/move/tests/common/mod.rs` | Live test helpers: `Sweep` (cleanup of scratch objects), `require_env`, `live_env`, `live_backend`. |
| `crates/move/tests/live_*.rs` | Live, ignored move tests. |
| `crates/move/tests/live_decisions.rs` | Live, ignored: review decisions on a dependency (Drop, Reference, Move). |
| `*/tests.rs` | Test roots: one per module that has tests. |
| `*/tests/*.rs` | Test files, grouped by subject under each module's tests directory. |

Test modules sit next to the code they test, in `<module>/tests.rs` and `<module>/tests/*.rs`.

## TUI (`crates/tui`)

Terminal UI. `update` and `render` are pure. Side effects are `Cmd`s, and their results come back as `Msg`s.

| Module | Purpose |
|---|---|
| `lib.rs` | Crate overview: Elm-style loop. |
| `state.rs` | `AppState`: everything the screen holds. |
| `profile_flow.rs` | Profile picker (`p`): opens, moves, asks for the name of a prod profile, and resets the screen after a switch. Pure. |
| `profile_flow/tests.rs` | Tests for the picker and the reset after a switch. |
| `update.rs` | Pure state transitions. Entry point for `update`. |
| `update/msg.rs` | The `Msg` type and its routing to the handlers. |
| `update/keys.rs` | Key handling: an open overlay or wizard first (`on_modal_key`), then the main list (`on_list_key`). |
| `update/filter.rs` | The filter bar: typing, history, applying. |
| `update/selection.rs` | Selecting and clearing objects. |
| `update/spaces.rs` | Switching spaces and the Spaces pane. |
| `update/detail.rs` | The detail view. |
| `render.rs` | Entry point for drawing. Pure: a function of `AppState`. |
| `render/panes.rs` | The Types, Objects and Preview panes. Includes `type_badge`. |
| `render/status.rs` | The status bar and the move log line. |
| `render/help.rs` | The help overlay. |
| `render/log_view.rs` | The move log screen (`L`): the list of logs and one log's records. |
| `render/preview.rs` | The preview pane. |
| `render/util.rs` | Shared drawing helpers. |
| `render/bulk_view.rs` | The bulk edit screens. |
| `render/copy_view.rs` | The copy screen. |
| `render/review_view.rs` | The move review. |
| `render/schema_view.rs` | The step 0 approval screen. |
| `render/tests.rs` | Test helpers and the root for render tests. |
| `render/tests/snapshot_tests.rs` | Snapshot tests. Snapshot files are in `render/tests/snapshots/`. |
| `render/tests/panes_tests.rs`, `render/tests/status_tests.rs` | Pane and status tests. |
| `*/tests.rs` | Test roots: one per module that has tests. |
| `*/tests/*.rs` | Test files, grouped by subject under each module's tests directory. |
| `runtime/live_tests.rs` | Root of the live UI tests. |
| `render/tests/copy_tests.rs` | Root of the copy screen and review render tests. |
| `render/tests/copy_tests/` | Copy screen and review tests. |
| `bulk/tests/` | Bulk edit tests: choosing, values, confirm. |
| `copy_flow/tests/` | Copy flow and progress tests. |
| `review/tests/` | Review tests: plan, answers, cursor. |
| `schema_flow/tests/` | Step 0 tests: approval and creation. |
| `markdown.rs` | Markdown to styled terminal lines. Pure. |
| `markdown/blocks.rs` | Block-level rendering. |
| `markdown/inline.rs` | Inline spans: bold, links, code. |
| `markdown/styles.rs` | Style choices for the renderer. |
| `diff.rs` | Line diff of two bodies, for the copy screen. |
| `bulk.rs` | Property edits (`e` and `g`). |
| `bulk/open.rs` | Opening a bulk edit: choosing targets. |
| `bulk/choose.rs` | Choosing the property to edit. |
| `bulk/value.rs` | Entering the value. |
| `bulk/confirm.rs` | The typed-count confirm and the write. |
| `bulk/access.rs` | Which properties are writable for which types. |
| `bulk/rows.rs` | Rows shown in the bulk pickers. |
| `bin_flow.rs` | Restore (`R`) and permanent delete (`D`) of Bin objects: the preview, the typed count, the reports. Pure. |
| `bin_flow/perform.rs` | The backend calls: restore, and the delete loop behind the backup gate. |
| `bin_flow/backup.rs` | `backup_before_delete`, the gate every permanent delete passes. Calls `anyherd_move::backup::write_bin`. |
| `bin_flow/restore_log.rs` | The restore log: one `<started>-<space>-restore.jsonl` per restore, in the moves folder, written before the first restore call. |
| `bin_flow/tests/` | Bin restore and delete tests, with a fake backend. |
| `render/bin_view.rs` | The restore and delete preview. |
| `review.rs` | Move review: types and the review state. Pure. |
| `review/planning.rs` | Builds the review plan from the graph. |
| `review/rows.rs` | Review rows. |
| `review/fetch.rs` | Reads the dependencies the plan needs after an answer, so a newly reachable object is loaded. |
| `review/decide.rs` | Accepting or changing a decision. |
| `review/keys.rs` | Key handling in the review. |
| `move_flow.rs` | The move setup: pick a target space, read the objects. |
| `move_flow/start.rs` | Starts the setup (`m`), the target picker, and choosing the target. |
| `move_flow/setup.rs` | Handles loaded nodes and archived or linked objects; runs reads until the planner needs nothing more. |
| `move_flow/types.rs` | Types of the move setup. |
| `copy_flow.rs` | The copy of a move (step 5). |
| `copy_flow/start.rs` | Opens the copy screen and handles the duplicate check result. |
| `copy_flow/screen.rs` | The copy screen state. |
| `copy_flow/keys.rs` | Keys on the copy screen. |
| `copy_flow/progress.rs` | Progress and result messages during the copy. |
| `copy_flow/util.rs` | Helpers: duplicate check, space names, typed count, error text. |
| `log_flow.rs` | The move log screen (`L`): list and opened-log state, open and read results, cursor and scroll. |
| `log_flow/keys.rs` | Keys on the move log screen. |
| `log_flow/tests.rs` | Move log screen tests: open, select, scroll, close. |
| `schema_flow.rs` | Step 0: the types and properties the target needs. |
| `schema_flow/types.rs` | Types for step 0. |
| `schema_flow/flow.rs` | Opens step 0 once types are loaded; handles applied creations. |
| `schema_flow/held.rs` | Objects held out because their type clashes; names of the creations. |
| `schema_flow/keys.rs` | Keys on the step 0 screen. |
| `runtime.rs` | The only module that does IO: terminal, events, backend calls. |
| `runtime/event_loop.rs` | Main loop: reads events and feeds `update`. |
| `runtime/perform.rs` | Runs a `Cmd` against the backend. |
| `runtime/loads.rs` | Backend reads for the UI: move nodes, labels, detail, choices; reads and writes property values. |
| `runtime/copy_run.rs` | The checks the copy screen shows before a run: duplicates and template conflicts (`checks_of`). The copy itself is `crates/move/src/copy_run.rs`. |
| `runtime/logs.rs` | Reads the moves folder and one move log, for the log screen. |
| `runtime/backends.rs` | The backend of each profile, and the commands run on the active one. Counts commands in flight, so a switch knows nothing is running. |
| `runtime/switch.rs` | Performs a switch the picker asked for: refused while a command runs, drops the old profile's queued results, keeps keys. |
| `runtime/locate.rs` | Locates objects after a reload; builds labels; marks mentions into other spaces. |
| `runtime/live_tests/` | Live, ignored UI tests. Helpers and scenarios. |
| `runtime/live_tests/permanent_live.rs` | Live, ignored: the move with `SourceAction::Permanent` (backup, copy, originals deleted for good) in the scratch spaces. |
| `runtime/live_tests/bin_actions_live.rs` | Live, ignored: Bin restore (`R`) and permanent delete (`D`) of a probe the test archives itself. |

## Binary (`bin/anyherd`)

| Module | Purpose |
|---|---|
| `main.rs` | Entry point and command-line parsing. Wires the command-line library (`crates/cli`) and the TUI together: it converts the opened profiles into the TUI's type. |
| `bin/anyherd/tests/live_cli.rs` | Live tests (`#[ignore]`) that run the compiled binary against `ANYHERD_TEST_SPACE`: `list` and `move --dry-run`. Writes nothing. |

## CLI (`crates/cli`)

| Module | Purpose |
|---|---|
| `lib.rs` | Module root: `config`, `list`, `move_cmd`, `profile_edit`, `profiles`, `setup`. |
| `config.rs` | `config.toml`: `[backend]` (the profile `default`) and `[profiles.<name>]` tables. `select` picks the profile for `--profile`. |
| `list.rs` | `anyherd list`: prints matching objects across spaces. |
| `list/tests.rs` | Tests for `list`. |
| `move_cmd.rs` | `anyherd move`: the entry points (`run`, `execute`) and the confirmation and copy output. The run is `anyherd_move::copy_run::copy_objects`, the same as the TUI's. |
| `move_cmd/plan.rs` | Plans the command's move: ids, spaces, the reads, held-out objects and duplicates. |
| `move_cmd/schema.rs` | Step 0 for the types the move copies, as the command line reports it. |
| `move_cmd/report.rs` | The dry run as text: the verdict, blockers, tables and notes. |
| `move_cmd/tests.rs` | Tests for `move_cmd`: space resolution, the dry-run refusal and the report text. |
| `move_cmd/ids.rs` | Parses `--ids-file` lines (plain ids or `anyherd list` rows) and keeps the source space's ids. Pure. |
| `move_cmd/ids/tests.rs` | Tests for the ids-file parser: line forms, comments, source-space selection, duplicates. |
| `setup.rs` | First-run pairing and key storage. |
| `setup/pairing.rs` | Pairing code prompt and validation. |
| `setup/key_file.rs` | Reads and writes a profile's key file. `ANYHERD_API_KEY` applies only to the default profile. |
| `setup/tests.rs` | Tests for setup. |
| `profile_edit.rs` | Text edits to config.toml for `profile add`, `default` and `remove` (`toml_edit`). Pure: text in, text out, checked with the app's own validation before it is returned. |
| `profiles.rs` | Opens a backend for every profile at start (the active one pairs; the others load a saved key only), as `OpenedProfile`. Also `rows` and `format_list` for `anyherd profile list`, which reads files only. |

## Finding things quickly

- **Where is a function?** Grep for `fn name` in the crate. Functions that are private to a file are `fn name`; shared ones are `pub(super)` or `pub`.
- **Where is a test?** Tests sit next to the module they test. The test name is the module path plus the name, so `bulk::tests::choose_tests::...` is in `crates/tui/src/bulk/tests/choose_tests.rs`.
- **Where is a snapshot?** `crates/tui/src/render/tests/snapshots/`. The file name follows the test's module path.
- **Where is a message handled?** The `Msg` variant is in `update/msg.rs`. Its handler is in `update.rs` or the matching `update/*.rs`.
- **Which tests are live?** Those marked `#[ignore]`. They are in `crates/backend/tests/`, `crates/move/tests/`, `crates/tui/src/runtime/live_tests/` and `bin/anyherd/tests/`. Do not run them without a request (CLAUDE.md).
- **Why is a file split this way?** The large files were split by subject, and each module root names its children. Read the root file first: it lists what is in the directory.
