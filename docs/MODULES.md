# Module map

A reference for finding code quickly. It lists where each crate's files live, and where to start for a change. The module list of each crate is in that crate's `MODULES.md` (linked below). The design rules and decisions are in `docs/DESIGN.md` and the crate's `DESIGN.md`; these files only say where things are. Keep them current when a module is added, moved or renamed. To check them, run `python -I scripts/checks/check_modules_map.py`. It reads this file and every MODULES.md in a crate folder or in `bin/anyherd`, and exits 1 if a named path no longer exists or a source file is not named. Test files are covered by the `*/tests/*.rs` rows, so the check does not flag a new test file, only a new source module.

Line counts are approximate and show the size of each file, so a large file is easy to spot.

- [crates/core/MODULES.md](../crates/core/MODULES.md): the pure core.
- [crates/backend/MODULES.md](../crates/backend/MODULES.md): the HTTP backend.
- [crates/move/MODULES.md](../crates/move/MODULES.md): the move executor and log.
- [crates/cli/MODULES.md](../crates/cli/MODULES.md): the command-line library.
- [crates/tui/MODULES.md](../crates/tui/MODULES.md): the terminal UI.
- [bin/anyherd/MODULES.md](../bin/anyherd/MODULES.md): the binary.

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

## Finding things quickly

- **Where is a function?** Grep for `fn name` in the crate. Functions that are private to a file are `fn name`; shared ones are `pub(super)` or `pub`.
- **Where is a test?** Tests sit next to the module they test. The test name is the module path plus the name, so `bulk::tests::choose_tests::...` is in `crates/tui/src/bulk/tests/choose_tests.rs`.
- **Where is a snapshot?** `crates/tui/src/render/tests/snapshots/`. The file name follows the test's module path.
- **Where is a message handled?** The `Msg` variant is in `update/msg.rs`. Its handler is in `update.rs` or the matching `update/*.rs`.
- **Which tests are live?** Those marked `#[ignore]`. They are in `crates/backend/tests/`, `crates/move/tests/`, `crates/tui/src/runtime/live_tests/` and `bin/anyherd/tests/`. Do not run them without a request (CLAUDE.md).
- **Why is a file split this way?** The large files were split by subject, and each module root names its children. Read the root file first: it lists what is in the directory.
