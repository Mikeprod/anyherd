# ADR-0017: Backups before moves and permanent deletes

- Status: Accepted
- Date: 2026-12-11 (always on; the Bin backup); 2026-12-12 (permanent delete backed up on the copy screen as well)
- Deciders: user
- Design sections: 8
- Supersedes: none

## Context

A move archives or deletes the originals. A bad copy plus an archive is a loss the user
cannot undo from anyterm. The backup is the recovery route when that happens. The
`anybackup` tool was considered in the design and dropped, since its code is not in the
project and there is no shell-out.

## Decision

- A backup of the moved originals is taken before any move, and it is always on. There is
  no switch to turn it off.
- It is written with `create_new`, synced, then read back and checked (header, end, count,
  id order, file sizes), before the move creates its log or any copy. A failed backup stops
  the move before any write. Format and location: `anyterm_move::backup`.
- Before a permanent delete, the Bin objects it will remove are backed up the same way, to
  `<data>/anyterm/backups/<started>-<space>-bin-delete.jsonl` (`anyterm_move::backup::write_bin`,
  called from `bin_flow/backup.rs`). Each object is read as a copy reads it, and file bytes
  are kept. The header's `target` is `null`, since nothing is copied, so a move's check
  refuses this file. A failed backup stops the delete before any call.
- The copy screen's permanent move (`P`) and the command line's `--permanent` take the same
  backup first.

## Consequences

- A move cannot start without a backup. A full disk stops it before any write.
- The backup reads each object, so it costs API calls before the move starts.

## Alternatives considered

- A backup off switch for speed. Rejected by the user on 2026-12-11.
- Shelling out to `anybackup`. Rejected: the code is not in the project.

## Verification

- `crates/move/src/backup/tests.rs`; `crates/move/src/exec/tests/backup_tests.rs`.
- Reading an archived file, or an archived object's node, is not checked live
  (API-NOTES, "Bin"); see ROADMAP.
