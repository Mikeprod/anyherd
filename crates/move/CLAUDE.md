# anyherd-move

Executes a move: copies, verifies, deletes the sources, and writes the move log and backups. Design: [DESIGN.md](DESIGN.md) (section 7). Modules: [MODULES.md](MODULES.md).

## Rules

- Root hard rules 1, 2 and 3 apply in full. Source deletion runs only after a passing verify, and the executor checks that in code (`exec/checks.rs`), not only in the UI.
- A backup is taken before every move and before every permanent delete. There is no off switch (ADR-0017).
- Each old id and new id is logged before the write that uses it (ADR-0016).
- Every step is idempotent. A re-run skips objects already logged as copied.
- Write the failing executor test first. The fake backend is in `exec/tests/fake_backend.rs`.
- Depends on `backend` and `core`.

## Logs and backups

When the user asks to check move logs, backups or Bin-restore logs, go straight to the folder below. Do not search the disk or the repo for them.

- Windows: `%USERPROFILE%\.local\share\anyherd\` (`moves\` for move logs, `backups\` for backups).
- Linux and macOS: `$XDG_DATA_HOME/anyherd/` when set, otherwise `~/.local/share/anyherd/`.

The folder is documented in `docs/user/move.md` ("Where the logs and backups are"). Read that section only if the folder is missing or empty.
