# ADR-0035: The CLI does not depend on the TUI

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 2 (crate layout), 5 (command line)
- Supersedes: none

## Context

The command line lives in `bin/anyterm/src/` and depends on the TUI crate in two places:

- `move_cmd.rs` calls `anyterm_tui::copy_objects` (around L120), so that a CLI move runs the same copy as the TUI (ADR-0006: "A run uses the TUI's own path").
- `profiles.rs` uses `anyterm_tui::ProfileBackend` (L10). `main.rs` calls `anyterm_tui::run` for the TUI itself, which is correct.

`docs/SPLIT-ROADMAP.md` option B publishes the CLI as its own library crate. While the CLI depends on `anyterm-tui`, that crate would pull in `ratatui` and `crossterm`. The backup and export commands in `docs/ROADMAP.md` also belong in that CLI crate, so the dependency has to go before they are built.

The copy run is not UI code. `copy_objects` and `copy_objects_decided` in `crates/tui/src/runtime/copy_run.rs` call the executor, the backup and the move log from `anyterm-move`. Their only TUI type is `ObjectNames`, a name map (`BTreeMap<ObjectId, String>`, in `crates/tui/src/copy_flow/screen.rs`). The functions that return `ObjectFailure` (`checks_of` and `check_failure`) are not called by `copy_objects`.

`ProfileBackend` (`crates/tui/src/runtime.rs`) is the TUI runtime's handle to an opened profile.

The layering in ADR-0001 says `tui -> move -> backend -> core`. A CLI crate that sits beside the TUI, above `move`, fits that rule. `scripts/check_architecture.py` (`ALLOWED`) checks normal and dev dependencies, so a CLI row that does not list `anyterm-tui` also forbids a dev dependency on it.

## Decision

1. `anyterm-cli` does not depend on `anyterm-tui`, in normal or dev dependencies. The binary `anyterm` may depend on both.
2. The copy run moves into `anyterm-move`: `copy_objects` and `copy_objects_decided`, their message helpers, and the type `ObjectNames`. The TUI calls them through `anyterm_move`. Their tests move with them.
3. `checks_of`, `check_failure`, `ObjectFailure` and `TargetChecks` stay in `anyterm-tui`. They are TUI messages. A move function that needs a check result returns a plain error and the TUI wraps it.
4. `ProfileBackend` stays in `anyterm-tui`. The CLI's profile code uses its own struct for an opened profile. `bin/anyterm/src/main.rs` converts that struct into `ProfileBackend` only when it calls `anyterm_tui::run`.
5. The new crate is `crates/cli` (package `anyterm-cli`, a library). It holds `list`, `move_cmd` (with `move_cmd/`), `setup/`, `config`, `profiles` and `profile_edit`, with their tests. Its allowed dependencies are `anyterm-move`, `anyterm-backend` and `anyterm-core`.
6. `bin/anyterm` keeps `main.rs` (the clap definitions and the wiring). It depends on `anyterm-cli` and `anyterm-tui`.
7. `scripts/check_architecture.py` gets a row `"anyterm-cli": {"anyterm-move", "anyterm-backend", "anyterm-core"}`, and the `anyterm` row gains `anyterm-cli`.
8. The command line behaves as before. `anyterm --help` and every flag are unchanged, and `docs/user/` needs no change for the split.

Dependency direction after the split:

```
anyterm (bin) -> anyterm-cli, anyterm-tui
anyterm-tui   -> anyterm-move -> anyterm-backend -> anyterm-core
anyterm-cli   -> anyterm-move -> anyterm-backend -> anyterm-core
```

## Consequences

- The CLI library carries no `ratatui` or `crossterm`, so option B can publish it. `cargo tree -p anyterm-cli` must list neither.
- The backup and export commands (`docs/ROADMAP.md`, backup and export plan) go into `crates/cli`.
- The move crate now holds user-facing message text for the copy run. The rules in ADR-0024 and ADR-0031 (names from a lookup, no ids in messages) still apply to that text, and its tests move with it.
- The TUI and the CLI share one copy function, so a change to the copy changes both, as ADR-0006 requires.
- ADR-0001 lists the crates. When this is built, its layout gains `anyterm-cli`. This record defines that crate, and ADR-0001 is not rewritten.
- The current code breaks this rule (see Context). That is expected until the split is built. `scripts/check_architecture.py` will fail on the CLI's `anyterm_tui` use until then, as it should once the CLI row exists.
- This record is built in phase 2 of `docs/SPLIT-ROADMAP.md`. Phase 2 waits for option B and for the answer on an outside user for the libraries. The roadmap's V1 row "Crate responsibilities: CLI split" stays In progress until it is built.

## Alternatives considered

- Keep the CLI calling `anyterm_tui` and publish a CLI crate that carries `ratatui` and `crossterm`. Rejected: a command-line library would depend on the UI for no reason.
- Put the copy run in a new crate between `move` and the CLI. Rejected: `anyterm-move` already holds the executor, the backup and the log, and the copy run's only TUI type is a name map. A new layer adds a crate without removing a dependency.
- Move `ProfileBackend` into `anyterm-move`. Rejected: it is the TUI runtime's handle, so it belongs with the TUI. The CLI needs only a small struct for an opened profile.
- No split (option A in `docs/SPLIT-ROADMAP.md`, the status quo). Then the CLI keeps calling `anyterm_tui`, and nothing in this record is built.

## Verification

Not yet. Checks to run when phase 2 is built:

- `cargo tree -p anyterm-cli` lists no `ratatui` or `crossterm`.
- `python -I scripts/check_architecture.py` passes with the `anyterm-cli` row.
- `cargo test --workspace` passes. The copy-run tests run in `anyterm-move`, and the TUI copy-flow tests still pass.
- `anyterm --help` and the subcommand help match the output from before the split.
- `bin/anyterm/tests/live_cli.rs` (ignored) runs one live CLI move on a scratch space when the user asks, as `docs/LIVE-TESTS.md` says.

## History

- 2026-12-20: recorded as Proposed. The rule came from `docs/SPLIT-ROADMAP.md`, decision 3 of 2026-12-20.
- 2026-12-20: accepted by the user. Option B is confirmed, with a named outside user for the libraries.
