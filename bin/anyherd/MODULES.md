# Module map: bin/anyherd

Part of the [module map](../../docs/MODULES.md). Rules for this crate are in [CLAUDE.md](CLAUDE.md).

## Binary (`bin/anyherd`)

| Module | Purpose |
|---|---|
| `main.rs` | Entry point and command-line parsing. Wires the command-line library (`crates/cli`) and the TUI together: it converts the opened profiles into the TUI's type. |
| `bin/anyherd/tests/live_cli.rs` | Live tests (`#[ignore]`) that run the compiled binary against `ANYHERD_TEST_SPACE`: `list` and `move --dry-run`. Writes nothing. |
