# ADR-0044: Backup commands print JSON with --json

- Status: Accepted
- Date: 2026-12-25
- Deciders: user (the 0.4 scope in scripts/roadmap_items.json already asked for JSON output; this record settles open question 24)
- Design sections: 5
- Open questions: 24
- Supersedes: none

## Context

The backup plan adds `anyherd backups list`, `backups show` and `backups check`. Open question 24 asked whether they should also print JSON, because scripts cannot read the text lines reliably. The question was open, and the design did not decide it.

The release 0.4 item `cli-backups` already plans "backup, restore and Bin commands, with JSON output". The question and the item disagreed, so this record settles it for the backup commands.

## Decision

1. `anyherd backups list`, `anyherd backups show` and `anyherd backups check` accept `--json`.
2. With `--json`, each command prints one JSON document on stdout. Its exit status is the same as the text output.
3. Without `--json`, the output stays as plain text, which is the default.
4. This record covers the three backup commands only. The restore and Bin commands in the same item need their own record when they are built.
5. The fields of each JSON document are set when the commands are built, and are documented in `docs/user/cli.md` at that time. Once a release includes them, renaming or removing a field is a breaking change.

## Consequences

- Open question 24 is closed. The backup list is no longer waiting for an answer in `docs/ROADMAP.md`.
- The backup commands in release 0.4 need `--json` before they ship. A test checks that the JSON output parses and carries the same objects as the text output.
- The restore and Bin commands still need their JSON decision before release 0.4 is cut.

## Alternatives considered

- Text output only. Rejected: scripts would have to parse the tab-separated lines, which change when the text changes.
- JSON as the default output. Rejected: it changes what people read in the terminal, and the text output is the one the user doc describes.

## Verification

Not built yet. When the commands are built, the CLI tests must check `--json` for each of the three commands, and `docs/user/cli.md` must document the flag and the fields.

## History

- 2026-12-25: recorded and accepted, settling open question 24.
