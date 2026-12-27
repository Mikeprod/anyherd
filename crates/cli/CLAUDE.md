# anyherd-cli

The command-line library: `list`, `move`, profiles, setup and config. It does not depend on the TUI. Design: [DESIGN.md](DESIGN.md) (section 5, command line). Modules: [MODULES.md](MODULES.md).

## Rules

- Never depends on `anyherd-tui` (ADR-0035). `check_architecture.py` enforces it.
- Uses the same planner and executor as the TUI (ADR-0006). Do not add a path that skips the dry run (root hard rule 3). A write needs `--confirm N`.
- `ANYHERD_API_KEY` applies to the default profile only. A profile's key is read from its key file.
- A change to a flag, a command or its output is a user change: update `docs/user/cli.md` and add a changelog entry.
- Depends on `move`, `backend` and `core`.
