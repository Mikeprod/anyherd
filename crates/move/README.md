# anyherd-move

The part of Anyherd that copies and moves Anytype objects between spaces, and checks the result.

This is one of the libraries behind [Anyherd](https://github.com/Mikeprod/anyherd), a terminal app for [Anytype](https://anytype.io) that browses, filters, bulk-edits and moves objects between spaces. Unofficial. Not affiliated with Anytype.

**To use the app, install [`anyherd`](https://crates.io/crates/anyherd) instead:** `cargo install anyherd`. This crate is published because the app depends on it. Its API can change in any release.

## What it holds

- The executor, which copies the planned objects and rewrites the links between them.
- The backup, written and read back before any copy.
- The check of each copy against its original. An original is archived or deleted only after its copy passes.
- The move log, written as the run goes, so an interrupted run leaves a record.

What a move copies, checks and removes is in the [move guide](https://github.com/Mikeprod/anyherd/blob/main/docs/user/move.md).


## The other crates

| Crate | Holds |
|---|---|
| [`anyherd-core`](https://crates.io/crates/anyherd-core) | Domain types, the filter language and the move planner |
| [`anyherd-backend`](https://crates.io/crates/anyherd-backend) | The client for the local Anytype API |
| [`anyherd-cli`](https://crates.io/crates/anyherd-cli) | The command line as a library |
| [`anyherd-tui`](https://crates.io/crates/anyherd-tui) | The terminal app: state, rendering and runtime |

How they fit together is in the [design](https://github.com/Mikeprod/anyherd/blob/main/docs/DESIGN.md), and each module is listed in the [module map](https://github.com/Mikeprod/anyherd/blob/main/docs/MODULES.md).

## Licence

[MIT](https://github.com/Mikeprod/anyherd/blob/main/LICENSE). Unofficial. Not affiliated with Anytype.

Made by [Mikeprod](https://github.com/Mikeprod).
