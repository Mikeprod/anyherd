# Module map: tui

Part of the [module map](../../docs/MODULES.md). Rules for this crate are in [CLAUDE.md](CLAUDE.md).

## TUI (`crates/tui`)

Terminal UI. `update` and `render` are pure. Side effects are `Cmd`s, and their results come back as `Msg`s.

| Module | Purpose |
|---|---|
| `lib.rs` | Crate overview: Elm-style loop. |
| `state.rs` | `AppState`: everything the screen holds. |
| `access_flow.rs` | What the key may do in each space, and the refusal of a write in a read-only one. Pure. |
| `access_flow/tests.rs` | Tests for the refusals and the reset after a profile switch. |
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
| `runtime/access.rs` | Reads the key's permissions and the own role in each shared space. |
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
