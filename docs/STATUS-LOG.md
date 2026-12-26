# Status log

Dated checks of the milestones, V1 items and open questions in `ROADMAP.md`. Each check is
appended as a new entry and never edited. How to run a check is in
[How to run a status check](ROADMAP.md#how-to-run-a-status-check).

### Status check 2026-12-19

- Split `docs/DESIGN.md` into decision records under `docs/adr/` (ADR-0001 to ADR-0028),
  with a template and an index, and rewrote the design to describe the current system.
- Set milestone statuses from the design's status notes. M5 and M5B are closed. M6 and M7
  are in progress. M8 and M9 are not started.
- Checked the branch list. The branches named in the design's status notes do not exist.
- Added the V1 open items, the verification debt and the after-V1 list from the design's
  open sections.
- Added `scripts/checks/check_adr.py` to the check script.

### Status check 2026-12-20

- Merged the lint and refactor work into `main` by fast-forward. No merge
  commit. `main` now holds the lints, the check script, the architecture check and the ADR
  records.
- Four work branches were in `main`. The CI and release work was not, and it
  was deferred until after V1.
- Left the branch merge row In progress. Only the CI and release work remained, and it was deferred.
- Recorded the 2026-12-20 full live run in `docs/LIVE-TESTS.md`: 57 of 57 passed.

### Status check 2026-12-20

- Deleted the work branches that were merged into `main`.
- `main` and the CI and release work remained. The latter was not merged.

### Status check 2026-12-20

- Ran the delete and Bin live tests on the scratch spaces: `live_delete`, `live_bin`,
  `live_backup`, and the TUI `live_tests` filter (9 tests). All passed. Recorded in
  `docs/LIVE-TESTS.md`.
- Set the V1 rows "Live run of the delete step" and "Live run of the Bin permanent delete" to
  Done, and the two matching rows in the verification debt table to passed.
- Left open: the content verify row (no dedicated assertion checked), the log viewer on a live
  log, structured backend errors, the help overlay recheck, the paging check, the narrow-window
  status bar and the loading `a` check. Ctrl+Q in modals and the copy-screen confirm wording
  still wait for your answers.

### Status check 2026-12-20

- Rechecked the help overlay against `keys.rs`. The only gap was the Bin's `r`, which needs
  a second press. Added that to the help line, and updated its snapshot.
- Set the V1 row "Help overlay lists every key" to Done. `cargo test -p anyterm-tui` passed
  (405 passed, 9 live ignored).

### Status check 2026-12-20

- The user answered `docs/OPEN-QUESTIONS.md`, question 15: Ctrl+Q inside a modal screen does nothing. Recorded in ADR-0029, and linked from open question 15 and ADR-0027.
- Added the unit test `ctrl_q_does_not_quit_inside_a_modal` (help overlay and filter bar). The code already behaved this way; the test pins it.
- Set the V1 row "Ctrl+Q inside modal screens" to Done. The screen check was still open at that time.

### Status check 2026-12-20

- The user chose option 1 for `docs/OPEN-QUESTIONS.md`, question 16: the copy screen confirm names the action. Recorded in ADR-0030. The prompt, the status hint and the wrong-count error now say "move", "move for good" or "copy".
- Added tests for the three prompts, the hint and the error. The user docs (`docs/user/move.md`, `docs/user/keys.md`) describe the named action.
- Set the V1 row "Copy screen confirm names the action" to Done. The screen check was still open at that time.

### Status check 2026-12-20

- Copy and move errors now name their objects from a lookup built when the copy screen opens (ADR-0031). The text replacement `name_ids` is gone. The error text covers every `ExecError` variant, with no catch-all arm.
- Errors before the run (the source reads and the backup) now name their objects too. They showed ids before.
- Set the V1 row "Structured backend errors" to Done. Backend errors stay text, because none names an object.
- Checks: `cargo test --workspace` (924 passed), `cargo clippy --workspace -- -D warnings`, `cargo fmt --check`, `scripts/checks/check_adr.py`.

### Status check 2026-12-20

- Wrote the live tests for two V1 rows: the content verify (`crates/move/tests/live_verify.rs`) and the log viewer on a live log (`crates/tui/src/runtime/live_tests/log_live.rs`). Neither has run against Anytype yet, so both rows are In progress.
- The large-space paging check already existed (`crates/backend/tests/live_paging.rs`, written 2026-12-18). It is slow and not run. Its row is In progress with the timing note.
- `docs/LIVE-TESTS.md` lists the two new tests; the total is 59.

### Status check 2026-12-20

- Ran `live_verify` on the scratch spaces (`cargo test -p anyterm-move --test live_verify -- --ignored --test-threads=1`): 1 passed. The copy with a body and a checked box passed the content verify, and the sweep deleted the original and the copy.
- Set the V1 row "Live run of the content verify" to Done. The log viewer and the paging check are not run yet.

### Status check 2026-12-20

- Ran `a_live_move_log_is_listed_and_read_back_by_the_viewer` (`cargo test -p anyterm-tui ... -- --ignored --test-threads=1`): 1 passed. A live move wrote its log to a temporary folder; the viewer listed it with the right source and target, and read every record back.
- Set the V1 row "Log viewer on a live log" to Done for the reading. The screen check was still open at that time.

### Status check 2026-12-20

- Ran `live_paging` (`cargo test -p anyterm-backend --test live_paging -- --ignored --nocapture`): 1 failed, in 143 s. The paging checks passed: the first page held 100 objects, the paged walk read 106 objects in 2 pages with every object made listed, and the one-go read matched. The cleanup then failed on one permanent delete with a connection error, so the test panicked on its cleanup assertion.
- Deleted the leftover (`manual-v1-bench-0074`) by hand. A later scan of `lj6qsa` found no `manual-v1-bench-*` objects.
- Left the row In progress. The test does not retry a failed delete; a retry on transport errors is the fix before a rerun.

### Status check 2026-12-20

- Added a retry to the permanent deletes in `live_paging` (up to 3 tries, with a pause), after the earlier run failed on one connection error in cleanup.
- Reran `live_paging`: 1 passed in 143 s. The paging checks passed, and all 101 objects made were removed. The scratch space holds no `manual-v1-bench-*` objects.
- Set the V1 row "Large-space paging check" to Done.

### Status check 2026-12-20

- Decided the narrow status bar (`docs/OPEN-QUESTIONS.md`, question 17): the object count stays on the right and the actions shorten first. Recorded in ADR-0032.
- Added `the_count_stays_visible_on_a_narrow_window`. It failed before the change, when the count was drawn past a 60-column edge.
- Set the V1 row "Status bar on a narrow window" to Done. The screen check was a new unchecked item at that time.

### Status check 2026-12-20

- Set M6 (Source deletion and log viewer) and M7 (Polish (V1)) to Closed. Both are finished on their own decisions; their remaining checks are listed in the V1 open items, as the "Closed" definition requires.
- M6: the delete step, the Bin permanent delete and the log reading passed live today. The log viewer screen check was still open at that time.
- M7: the remaining screen checks (narrow status bar, copy-screen wording, Ctrl+Q in modals) and the `a` loading check sit in the V1 open items.
- V1 stays In progress. Its open items are unchanged: the `a` loading check, the screen checks, and the branch merge row.

### Status check 2026-12-20

- Set the V1 row "Loading and refused `a` on screen" to In progress. The code and the unit test `select_all_waits_until_the_list_is_complete` are built.
- Added the screen check for the `(loading more)` status and the refused `a` with its notice. It was unchecked until someone ran it by hand.

### Status check 2026-12-20

- Ran `scripts/manual-v1-bulk.ps1` on `lj6qsa`: 110 notes made, 114 active objects in the space. Names of the notes are in the body text, not the name field (the list shows the first line).
- On screen 2026-12-20: the refused `a` showed "the objects are still loading: select all once they are listed" in red, and `a` after loading selected every object ("115 selected"). Confirmed.
- The `(loading more)` status is not checked by hand. The loading window is about 150 ms for 114 objects, too short to read on screen. It is covered by `status_tests.rs`. The checklist item says so.
- Set the V1 row "Loading and refused `a` on screen" to Done. The 110 bulk notes are still in `lj6qsa` until they are archived.

### Status check 2026-12-20

- Correction to the entry above: the 110 bulk notes are no longer in `lj6qsa`. They were archived with `scripts/manual-v1-bulk.ps1 -Remove`, then permanently deleted. Each id was matched by its body text (`manual-v1-bulk-NNN`) before the delete. All 110 return 410 afterwards.
- The Bin of `lj6qsa` holds one object: `anyterm-fixture-bin-target`, which the live tests use. It was left alone.

### Status check 2026-12-20

- Ran `live_paging` with `ANYTERM_BENCH_COUNT=500` in `lj6qsa` (the several-hundred case, and past the two-page boundary). Results:
  - first page: 100 objects in 29 ms (the 2026-12-20 run with 101 objects: 38 ms);
  - paged walk: 6 pages, 505 distinct objects, 256 ms (101 objects: 2 pages, 154 ms);
  - one-go read: 505 objects in 246 ms (101 objects: 151 ms).
- The numbers are not comparable across the two runs, because the object count differs (505 against about 105). The first page is the same size in both runs and is about as fast. The walk and the one-go read grow with the number of objects, so they are larger here.
- All 500 objects made were listed by the paged walk. The test failed on none of its checks.
- Cleanup finished: the test passed (1 passed, 948.7 s). The 500 objects were permanently deleted. Afterwards `lj6qsa` has 4 active objects, none named `manual-v1-bench-*`, and its Bin holds 1 (`anyterm-fixture-bin-target`).
- This is list paging only. "Preview on a space of several hundred objects" (ADR-0026) is not checked by this run: the preview pane needs a look on screen.

### Status check 2026-12-20

- Screen checks confirmed by hand, reported by the user on 2026-12-20: the narrow status bar, the copy-screen wording, Ctrl+Q inside modals, and the log viewer. The V1 rows for these four now say so.
- The preview on a space of several hundred objects was checked by hand on 2026-12-19, reported by the user. Its debt row is updated.
- Still open for V1: the CI and release merge row (decision: close it for V1), email and phone property writes (ADR-0028, decision: V1 or after), and the four untracked files. The V1 row stays In progress until these are settled.

### Status check 2026-12-20

- Decided: the CI and release work is the last change merged before the v1 release. Recorded in ADR-0033, which amends ADR-0022's "no CI before v1" timing. The Branch merge row is updated.
- A test merge of the CI and release work into `main` conflicts in `CLAUDE.md`, `README.md` and `docs/DESIGN.md`. Nothing was merged.
- Decided: email and phone property writes are after V1. Added to the after-V1 table.
- Decided: `docs/BACKUP-CLI-ROADMAP.md` and `docs/SPLIT-ROADMAP.md` are left out of git for now.
- The Branch merge row stays In progress until the merge is made.

### Status check 2026-12-20

- Decided: the user docs get a link and anchor check, run by `scripts/checks/check_links.py` in `scripts/check.ps1` and `scripts/check.sh`. Recorded in ADR-0034 and listed in DESIGN section 10.
- Not yet run end to end: `scripts/check.ps1` and `scripts/check.sh` on this change. Their cargo steps were not run for it.

### Status check 2026-12-20

- Removed `docs/V1-CHECKLIST.md`. Its open items are now in this file, and its finished items are recorded in the rows above. The file stays in git history.
- Added to the V1 open items: the mixed selection move run and the move log check (checklist section 4, both unchecked).
- Added to the verification debt: the body link `Reference` in a full move (not run live), the Bin restore log (built, not run live), and the scratch-space fixtures after the 2026-12-19 empty-Bin.
- Added to the after-V1 table: verify does not compare the body of an object with mentions (checklist section 5).
- Set the verification debt row for content verify on a live move to Passed 2026-12-20. It had said "Not run live", which the `live_verify` run of the same day contradicts.
- Earlier status log entries still name the checklist by its old path. They are records and are not edited.

### Status check 2026-12-20

- Deleted an old backup branch.

### Status check 2026-12-20

- ADR-0035 (the CLI does not depend on the TUI) is accepted. The user confirmed option B: a named outside user needs the libraries.
- Added the `anyterm-cli` row and the TUI-edge message to `scripts/checks/check_architecture.py`. The check failed on the code until the code move was built.
- Built phase 2 on the CLI split branch: `crates/cli` holds the command line, and the copy run is in `anyterm-move` (`copy_run`). The TUI keeps `checks_of`. The code move and the module map were separate commits.
- Checks on the code: `cargo build --workspace`, `cargo test --workspace` (no failures), `cargo clippy --workspace -- -D warnings`, `cargo fmt --all --check`, `check_architecture.py`, `check_modules_map.py`, `check_adr.py`, `check_links.py`. `cargo tree -p anyterm-cli` lists no `ratatui` or `crossterm`.
- Ran the live CLI tests (`cargo test -p anyterm --test live_cli -- --ignored --test-threads=1`) after the fixtures: 8 of 8 passed, on the scratch spaces. The CLI split row is Done. The `anyterm-cli` architecture row and the TUI-edge message stay in the check.
- Open: the branch is not merged. `docs/SPLIT-ROADMAP.md` phase 2 is marked done, and its "Current state" section is kept as it was before the split.

### Status check 2026-12-20

- Checked live the `403 not_created_by_this_key` body on a permanent delete of an object made in the app (`this-anytype-manual-object`, in the Bin of `lj6qsa`). The 403 came back with a top-level `code`, as `writes.rs` reads it, and the object stayed in the Bin. Recorded in `docs/API-NOTES.md` ("Permanent delete of an app-created object") and `docs/LIVE-TESTS.md` (Known gaps). No code change was needed.
- The 2026-12-12 and 2026-12-07 notes in `docs/API-NOTES.md` and the LIVE-TESTS line that claimed a 2026-12-19 confirmation were corrected. Earlier entries are not edited.

### Status check 2026-12-20

- The user ran the mixed selection move by hand: one task and one file, selected together and moved to the target scratch space in one run. Both were copied, and the copy screen counts match.
- Set the V1 row "Mixed selection move run" to Done. The move log row stays In progress: its check is not confirmed yet.

### Status check 2026-12-20

- Checked the move log `1797793971-lj6qsa-to-stoaya.jsonl` in the moves folder, after the target file and task were removed. The file was copied with a new id (`bafyreicq6aq…`), and the task with `bafyreibl52…`. Both are in `stoaya`. `verify` passed with "2 copies".
- The sources in `lj6qsa` were archived (`delete` with `"permanent":false`), not permanently deleted.
- Set the V1 row "Move log of a run" to Done.
- Earlier run `1797617277` (2026-12-18) is not changed. It reused the target's file object id (`bafyreiabixoab…`) and its log has no `reuse` line for the file. That behaviour is still open and not recorded in ADR-0013 or `docs/API-NOTES.md`. The 2026-12-20 check does not depend on it.

### Status check 2026-12-20

- Decided: a duplicate the user confirms with `c` is always copied, even when the target holds an equal object. Recorded in ADR-0037. The change is in `exec/copy.rs`, with a unit test.
- Confirmed live (`live_file_upload.rs`, `stoaya`): an upload of bytes the space already holds returns the existing file's id, whatever the name. Recorded in `docs/API-NOTES.md`. This is why the 2026-12-20 file copy looked held.
- Built: a moved file with a same-named target file of the same bytes is reused, not uploaded, and not asked about. It is logged `reuse`, and its links point at the target's file. The copy screen shows it as a yellow "held since it already exists" row. A same-named file with other bytes is still a duplicate. ADR-0037.
- Live check passed 2026-12-20 (`live_file_reuse.rs`): a task mentioning a same-bytes file the target holds moves with `reuse` for the file, no upload, and the copy points at the target's file.
- The command line shows the same reused files: the dry run lists them under "Held since it already exists, not uploaded", and the run line says how many were already in the target (`cli.md`).
- Not run live: a `c` on a live non-file duplicate.

### Status check 2026-12-20

- The CLI split work was merged into `main` by fast-forward. The CLI split row now says it is in `main`.
- Deleted the merged work branches locally. The branch list was now `main` and the CI and release work.
- The Branch merge row stays In progress. Only the CI and release work remained, and its merge was the last V1 step (ADR-0033).
- This change is made directly on `main`, by exception to the branch rule in `CLAUDE.md`, at the user's request.

### Status check 2026-12-20

- The CI and release work is merged into `main`. The four conflicts were resolved by hand: `.gitattributes` keeps both LF rules; `CLAUDE.md` keeps `main`'s commit and dates rules and adds the changelog rule; `README.md` keeps "Developing" and adds "Contributing" and "Licence"; `docs/DESIGN.md` takes the CI scope with ADR-0033 cited, and keeps `main`'s check list with one CI sentence.
- The merge commit also fixed `docs/MODULES.md`, which pointed at a place that no longer holds the template rules. It now cites `docs/OPEN-QUESTIONS.md` question 12 and ADR-0014 and ADR-0015. The full `scripts/check.ps1` run failed on that line, with its tests and clippy passing. After the fix, the decision-records, module-map, link and architecture checks pass when run on their own. The full script has not been re-run since the fix.
- Set the V1 row "Branch merge" to Done. Every V1 open item in this file is now Done.

### Status check 2026-12-21

- Added the release pipeline for crates.io, the docs site, nightly builds and the weekly `cargo deny` audit, recorded in ADR-0039. Nothing has run on GitHub yet; the first run of each workflow is listed in `docs/RELEASE.md`.
- Added the package managers row to After V1. Homebrew, Scoop and winget are out of the first release.

### Status check 2026-12-26

- Set the 0.1.0 row to Done. Every item in the 0.1.0 open list was already Done, and the code is built and checked.
- The row's note records a gap: `v0.1.0` exists only as a local tag (created 2026-12-21). It was never pushed, and no GitHub release or crates.io version exists for 0.1.0. `CHANGELOG.md` still has a `[0.1.0] - 2026-12-21` section. 0.2.0 (2026-12-24) is the first published release. Not checked: whether the release workflow failed for 0.1.0, or the tag was made by hand.

### Status check 2026-12-26

- Correction to the entry above. The 0.1.0 row set to Done was wrong, and the row is removed. Release 0.1.0 was the old anyterm project, and it was deleted. anyherd 0.2.0 (2026-12-24) is the first published release.
- The M0 to M7 table is the first scope, which was stopped at M7. Its open items are now under "Items closed at M7", all Done. The later GitHub milestones (0.3 to 1.4) hold the wider plan. M8 and M9 point to milestone 0.6.
- The open questions are no longer kept in `docs/OPEN-QUESTIONS.md`. They are issues labelled `question` in the GitHub project. The roadmap's waiting table gives their issue numbers. The earlier entries that name the file are not edited.
- Dropped the milestone line from ADR-0023. Its scope is the first scope (M0 to M7), which no roadmap row now cites.

### Status check 2026-12-26

- `docs/OPEN-QUESTIONS.md` is no longer in the repo. The open questions are issues labelled `question` in the GitHub project. Entries above that name the file are records and are not edited.
- Kept the local and remote tags `v0.1.0` and `v0.1.0-rc.1`, and the `[0.1.0]` and `[0.1.0-rc.1]` sections in `CHANGELOG.md`. Kept the ADR records and their index as they are, including the "V1" wording.
