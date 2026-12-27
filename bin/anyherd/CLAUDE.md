# anyherd (binary)

Wiring only: it parses the command line, opens the profiles, and hands them to the command-line library or the TUI. Modules: [MODULES.md](MODULES.md).

## Rules

- No move, filter or planner logic here. Put it in the crate that owns it.
- May depend on `cli` and `tui`, and on any other workspace crate.
- The live test `bin/anyherd/tests/live_cli.rs` runs only when the user asks, against `ANYHERD_TEST_SPACE` (root hard rule 1).
