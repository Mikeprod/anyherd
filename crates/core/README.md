# anyherd-core

The domain types, filter language and move planner of Anyherd. It is pure: it does no I/O and knows nothing about HTTP, files or the terminal.

This is one of the libraries behind [Anyherd](https://github.com/Mikeprod/anyherd), a terminal app for [Anytype](https://anytype.io) that browses, filters, bulk-edits and moves objects between spaces. Unofficial. Not affiliated with Anytype.

**To use the app, install [`anyherd`](https://crates.io/crates/anyherd) instead:** `cargo install anyherd`. This crate is published because the app depends on it. Its API can change in any release.

## What it holds

- Types for spaces, objects, object types and properties.
- The filter language, such as `type:task -archived`: `parse_filter` and `Filter`.
- The move planner in `plan`, which works out the objects a move needs and the links between them.
- The planner for bulk property edits: `plan_set`.

## Example

```rust
use anyherd_core::parse_filter;

let filter = parse_filter("type:task -archived")?;
filter.check_supported()?;
```

The syntax is described in the [filter guide](https://github.com/Mikeprod/anyherd/blob/main/docs/user/filters.md).

## The other crates

| Crate | Holds |
|---|---|
| [`anyherd-backend`](https://crates.io/crates/anyherd-backend) | The client for the local Anytype API |
| [`anyherd-move`](https://crates.io/crates/anyherd-move) | The move executor, move log, backups and checks |
| [`anyherd-cli`](https://crates.io/crates/anyherd-cli) | The command line as a library |
| [`anyherd-tui`](https://crates.io/crates/anyherd-tui) | The terminal app: state, rendering and runtime |

How they fit together is in the [design](https://github.com/Mikeprod/anyherd/blob/main/docs/DESIGN.md), and each module is listed in the [module map](https://github.com/Mikeprod/anyherd/blob/main/docs/MODULES.md).

## Licence

[MIT](https://github.com/Mikeprod/anyherd/blob/main/LICENSE). Unofficial. Not affiliated with Anytype.

Made by [Mikeprod](https://github.com/Mikeprod).
