# anyherd-tui

The terminal app of Anyherd, built with [ratatui](https://ratatui.rs): three panes, a filter bar, and the screens for editing, reviewing and moving objects.

This is one of the libraries behind [Anyherd](https://github.com/Mikeprod/anyherd), a terminal app for [Anytype](https://anytype.io) that browses, filters, bulk-edits and moves objects between spaces. Unofficial. Not affiliated with Anytype.

**To use the app, install [`anyherd`](https://crates.io/crates/anyherd) instead:** `cargo install anyherd`. This crate is published because the app depends on it. Its API can change in any release.

## What it holds

- `AppState`, and `update`, which turns a message into a new state and a list of commands. It is pure.
- `render`, which draws a state. It is pure too, so the screens are covered by snapshot tests.
- `run`, the runtime that talks to Anytype and the terminal.

The screens are described in the [terminal app guide](https://github.com/Mikeprod/anyherd/blob/main/docs/user/tui.md), and every key is in [Keys](https://github.com/Mikeprod/anyherd/blob/main/docs/user/keys.md).


## The other crates

| Crate | Holds |
|---|---|
| [`anyherd-core`](https://crates.io/crates/anyherd-core) | Domain types, the filter language and the move planner |
| [`anyherd-backend`](https://crates.io/crates/anyherd-backend) | The client for the local Anytype API |
| [`anyherd-move`](https://crates.io/crates/anyherd-move) | The move executor, move log, backups and checks |
| [`anyherd-cli`](https://crates.io/crates/anyherd-cli) | The command line as a library |

How they fit together is in the [design](https://github.com/Mikeprod/anyherd/blob/main/docs/DESIGN.md), and each module is listed in the [module map](https://github.com/Mikeprod/anyherd/blob/main/docs/MODULES.md).

## Licence

[MIT](https://github.com/Mikeprod/anyherd/blob/main/LICENSE). Unofficial. Not affiliated with Anytype.

Made by [Mikeprod](https://github.com/Mikeprod).
