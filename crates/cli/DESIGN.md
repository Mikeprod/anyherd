# anyherd-cli: design

Part of the [design](../../docs/DESIGN.md). The section numbers are the ones used there.
The command line is part of section 5; the shared rules it follows are in section 8 of the global design (`docs/DESIGN.md`, the safety rules).

## 5. Screens and keybindings: command line

### Command line

`anyherd move` runs the same planner and executor as the TUI, without the screens
(ADR-0006).

- `anyherd move --from <space> --to <space> <object-id>... --dry-run` prints the plan and
  writes nothing.
- Without `--dry-run`, it needs `--confirm N`, where N is the number of objects the plan
  moves.
- `--permanent` deletes the originals for good (ADR-0019). `--ids-file <path>` or
  `--ids-file -` reads the ids. `--show-ids` adds the ids to the dry run's tables.
- `anyherd auth` pairs with the desktop app and saves a key. `anyherd profile list`, `add`, `default`, `prod` and `remove` manage the profiles in the config file (docs/user/cli.md).
- `anyherd move` refuses a source or a target the key can only read, before it reads any object,
  with `--dry-run` too. A permission that cannot be read refuses nothing.
- `anyherd profile list` makes no request. Its ACCESS column is the permission saved at pairing,
  in `<key file>.permission`. It is unknown when the key file is newer than that file.
- `anyherd list [--filter <FILTER>]` lists objects, one tab-separated line each
  (space, id, name).
- Planned for 0.4, not built: the `anyherd backups` commands print JSON with `--json` (ADR-0044).
