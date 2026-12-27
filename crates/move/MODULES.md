# Module map: move

Part of the [module map](../../docs/MODULES.md). Rules for this crate are in [CLAUDE.md](CLAUDE.md).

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
| `exec/template_copy.rs` | Copies templates in a move: creates one, or reuses an identical one in the target, following the template rules in open question 12, GitHub issue #168 (ADR-0014, ADR-0015). |
| `exec/duplicates.rs` | Finds existing copies in the target, so a rerun reuses them. |
| `exec/links.rs` | Rewrites links and mentions to point at copies. |
| `exec/markdown_copy.rs` | Copies a note's body as blocks (`copy_blocks`), and gives the markdown the reuse check compares (`copy_markdown`). |
| `exec/order.rs` | The order in which objects are copied. |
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
| `copy_run.rs` | Runs the copy of a move: reads the sources, takes the backup, writes the move log and copies the objects. Used by the TUI and `anyherd move`. Holds the error text of a copy (`exec_text`) and `ObjectNames`. Its tests (`discard_tests`, `name_tests`) cover the error text and the removal of a refused run's log. |
| `crates/move/tests/common/mod.rs` | Live test helpers: `Sweep` (cleanup of scratch objects), `require_env`, `live_env`, `live_backend`. |
| `crates/move/tests/live_*.rs` | Live, ignored move tests. |
| `crates/move/tests/live_decisions.rs` | Live, ignored: review decisions on a dependency (Drop, Reference, Move). |
| `*/tests.rs` | Test roots: one per module that has tests. |
| `*/tests/*.rs` | Test files, grouped by subject under each module's tests directory. |

Test modules sit next to the code they test, in `<module>/tests.rs` and `<module>/tests/*.rs`.
