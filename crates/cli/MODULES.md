# Module map: cli

Part of the [module map](../../docs/MODULES.md). Rules for this crate are in [CLAUDE.md](CLAUDE.md).

## CLI (`crates/cli`)

| Module | Purpose |
|---|---|
| `lib.rs` | Module root: `config`, `list`, `move_cmd`, `profile_edit`, `profiles`, `setup`. |
| `config.rs` | `config.toml`: `[backend]` (the profile `default`) and `[profiles.<name>]` tables. `select` picks the profile for `--profile`. |
| `config/migrate.rs` | Moves an older settings file to the current version: plans the change, asks, keeps a copy and writes the new file. |
| `config/migrate/tests.rs` | Tests for the migration, with a made-up step from version 1 to 2. |
| `config/moves.rs` | Settings that were renamed or moved: reads the old name or place, with a warning. |
| `config/version.rs` | The version of the settings file: reads `[settings].version` and refuses a file this release does not support. |
| `list.rs` | `anyherd list`: prints matching objects across spaces. |
| `list/tests.rs` | Tests for `list`. |
| `move_cmd.rs` | `anyherd move`: the entry points (`run`, `execute`) and the confirmation and copy output. The run is `anyherd_move::copy_run::copy_objects`, the same as the TUI's. |
| `move_cmd/plan.rs` | Plans the command's move: ids, spaces, the reads, held-out objects and duplicates. |
| `move_cmd/schema.rs` | Step 0 for the types the move copies, as the command line reports it. |
| `move_cmd/report.rs` | The dry run as text: the verdict, blockers, tables and notes. |
| `move_cmd/tests.rs` | Tests for `move_cmd`: space resolution, the dry-run refusal and the report text. |
| `move_cmd/ids.rs` | Parses `--ids-file` lines (plain ids or `anyherd list` rows) and keeps the source space's ids. Pure. |
| `move_cmd/ids/tests.rs` | Tests for the ids-file parser: line forms, comments, source-space selection, duplicates. |
| `setup.rs` | First-run pairing and key storage. |
| `setup/pairing.rs` | Pairing code prompt and validation. |
| `setup/permission_file.rs` | The permission granted at pairing, saved next to the key file for `profile list`. |
| `setup/key_file.rs` | Reads and writes a profile's key file. `ANYHERD_API_KEY` applies only to the default profile. |
| `setup/tests.rs` | Tests for setup. |
| `profile_edit.rs` | Text edits to config.toml for `profile add`, `default` and `remove` (`toml_edit`). Pure: text in, text out, checked with the app's own validation before it is returned. |
| `profiles.rs` | Opens a backend for every profile at start (the active one pairs; the others load a saved key only), as `OpenedProfile`. Also `rows` and `format_list` for `anyherd profile list`, which reads files only. |
| `crates/cli/tests/settings_samples.rs` | Loads every sample in `crates/cli/tests/settings/`: the first-run settings file of each release, and complete files whose two profiles are checked value by value. |
