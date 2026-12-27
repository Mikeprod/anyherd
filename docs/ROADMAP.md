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
4. Run `python -I scripts/checks/check_adr.py`. It checks the status values and the log order.
5. If a status check finds a decision that changed, write an ADR (`docs/adr/TEMPLATE.md`)
   and link it from the roadmap entry. Do not change the decision in this file.

Status values for milestones: `Done`, `Closed`, `In progress`, `Not started`, `Blocked`.

## Milestones

The first scope is M0 to M7. It was the plan for the first release, anyterm 0.1.0, which was stopped at M7. That release was deleted. anyherd 0.2.0 (2026-12-24) is the first published release. M8 and M9 are not built; they are in the later GitHub milestones (0.6). The goals in `docs/DESIGN.md` section 1 are wider than M0 to M7.

Later work is planned in the [GitHub milestones](https://github.com/Mikeprod/anyherd/milestones), one per
release. Not planned: a gRPC backend (ADR-0002) and support for the v1 API (ADR-0023).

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
| M7 | Polish: help overlay, errors, performance on large spaces | Closed | Built: pagination, preview delay, Bin pane, labels, notices, default confirmation, template diff, narrow status bar. Remaining checks sit in the list of items closed at M7 | ADR-0007, 0024, 0025, 0026, 0031, 0032 |
| M8 | Create objects | Not started | After M7; in GitHub milestone 0.6. Needs `POST .../objects` confirmed in a live run | — |
| M9 | Create properties | Not started | After M8. Needs a spike first; changes a type's definition | — |

## Items closed at M7

These were the checks for the first scope. All are Done. Each row names where its decision lives.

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
| Branch merge | Done | The CI and release work merged into `main` (2026-12-20), the last change before the first release (ADR-0033). Its conflicts in `.gitattributes`, `CLAUDE.md`, `README.md` and `docs/DESIGN.md` were resolved in that merge. Merged work branches were deleted (2026-12-20) |
| Crate responsibilities: CLI split | Done | Merged into `main` by fast-forward. The command line is in `crates/cli` and does not depend on the TUI (ADR-0035). `cargo tree -p anyherd-cli` lists no `ratatui` or `crossterm`. Live CLI tests passed 2026-12-20 |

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

## Waiting for an answer

Work that cannot start until the user answers questions in the [GitHub project](https://github.com/Mikeprod/anyherd/issues?q=is%3Aissue+is%3Aopen+label%3Aquestion).
Each open question is an issue labelled `question`. The numbers below are the question numbers in its title. When an answer is recorded, the work moves on.

| Work | Release | Waiting on | Notes | Labels and type |
|---|---|---|---|---|
| Restore from a backup | 0.4 | Q18 to Q23 (issues #174 to #179) | Needs its decision record (`restore-decisions`) before any code | `question` on each of #174 to #179; no issue type set |
| Export of spaces | 1.3 | Q25 to Q27 (issues #181 to #183) | Needs a read-only spike and its decision record (`export-decisions`) first | `question` on each of #181 to #183; no issue type set |
