# anyherd-cli

The command line of Anyherd as a library: `list`, `move`, `profile` and pairing. The `anyherd` program reads the arguments and calls this crate.

This is one of the libraries behind [Anyherd](https://github.com/Mikeprod/anyherd), a terminal app for [Anytype](https://anytype.io) that browses, filters, bulk-edits and moves objects between spaces. Unofficial. Not affiliated with Anytype.

**To use the app, install [`anyherd`](https://crates.io/crates/anyherd) instead:** `cargo install anyherd`. This crate is published because the app depends on it. Its API can change in any release.

## What it holds

- `list`: print the objects that match a filter.
- `move_cmd`: plan a move, or run one after a confirmation with the number of objects.
- `profiles` and `profile_edit`: read and change the profiles in the configuration file.
- `config` and `setup`: the configuration file and the first pairing.

The commands and their options are in the [command line guide](https://github.com/Mikeprod/anyherd/blob/main/docs/user/cli.md).


## The other crates

| Crate | Holds |
|---|---|
| [`anyherd-core`](https://crates.io/crates/anyherd-core) | Domain types, the filter language and the move planner |
| [`anyherd-backend`](https://crates.io/crates/anyherd-backend) | The client for the local Anytype API |
| [`anyherd-move`](https://crates.io/crates/anyherd-move) | The move executor, move log, backups and checks |
| [`anyherd-tui`](https://crates.io/crates/anyherd-tui) | The terminal app: state, rendering and runtime |

How they fit together is in the [design](https://github.com/Mikeprod/anyherd/blob/main/docs/DESIGN.md), and each module is listed in the [module map](https://github.com/Mikeprod/anyherd/blob/main/docs/MODULES.md).

## Licence

[MIT](https://github.com/Mikeprod/anyherd/blob/main/LICENSE). Unofficial. Not affiliated with Anytype.

Made by [Mikeprod](https://github.com/Mikeprod).
