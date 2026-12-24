# anyherd-backend

The Anytype API client of Anyherd. It talks to the Anytype desktop app on the same computer, over its local HTTP API (v2).

This is one of the libraries behind [Anyherd](https://github.com/Mikeprod/anyherd), a terminal app for [Anytype](https://anytype.io) that browses, filters, bulk-edits and moves objects between spaces. Unofficial. Not affiliated with Anytype.

**To use the app, install [`anyherd`](https://crates.io/crates/anyherd) instead:** `cargo install anyherd`. This crate is published because the app depends on it. Its API can change in any release.

## What it holds

- The `Backend` trait: what the app needs from Anytype, so tests can use a fake one.
- `HttpBackend`: the implementation over HTTP, with paced writes and a retry when Anytype limits the rate.
- Pairing with the desktop app, to get an API key.
- `ApiKey`, which is redacted in debug and log output.

## Example

```rust,no_run
use anyherd_backend::{ApiKey, Backend, HttpBackend};

let key = ApiKey::new(std::env::var("ANYHERD_API_KEY")?)?;
let backend = HttpBackend::new("http://127.0.0.1:31009", "2025-11-08", &key)?;
for space in backend.spaces().await? {
    println!("{}", space.name);
}
```

The endpoints it uses are in the [API reference](https://github.com/Mikeprod/anyherd/blob/main/docs/API-REFERENCE.md). What has been confirmed against a running app is in the [API notes](https://github.com/Mikeprod/anyherd/blob/main/docs/API-NOTES.md).

## The other crates

| Crate | Holds |
|---|---|
| [`anyherd-core`](https://crates.io/crates/anyherd-core) | Domain types, the filter language and the move planner |
| [`anyherd-move`](https://crates.io/crates/anyherd-move) | The move executor, move log, backups and checks |
| [`anyherd-cli`](https://crates.io/crates/anyherd-cli) | The command line as a library |
| [`anyherd-tui`](https://crates.io/crates/anyherd-tui) | The terminal app: state, rendering and runtime |

How they fit together is in the [design](https://github.com/Mikeprod/anyherd/blob/main/docs/DESIGN.md), and each module is listed in the [module map](https://github.com/Mikeprod/anyherd/blob/main/docs/MODULES.md).

## Licence

[MIT](https://github.com/Mikeprod/anyherd/blob/main/LICENSE). Unofficial. Not affiliated with Anytype.

Made by [Mikeprod](https://github.com/Mikeprod).
