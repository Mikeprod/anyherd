# Demo recordings

The README shows two animated demos: `tui.gif` (the terminal app) and `cli.gif` (the command line). They are made with [VHS](https://github.com/charmbracelet/vhs) from the `.tape` scripts in this folder.

## Record

1. Install the tools: VHS and ttyd. On Windows, `winget install --id charmbracelet.vhs` and `winget install --id tsl0922.ttyd`. VHS also needs ffmpeg. On macOS, `brew install vhs ttyd ffmpeg`.
2. Build the debug binary from the repository root: `cargo build -p anyherd`.
3. Record all three in order, from the repository root:

   ```sh
   bash docs/media/record.sh
   ```

   The order is fixed: `cli.tape`, then `tui.tape`, then `move.tape`. The two read-only clips run first, so the move clip is the last to change the scratch spaces. The script stops at the first failed recording. To record one clip, run `vhs docs/media/<name>.tape`.

   `demo-env.sh` defines `anyherd` as a shell function that runs the debug build of this checkout, through its full `anyherd.exe` path on Windows.
4. Check the GIFs before you commit them.

## What the recordings show

- All use only the scratch spaces, `anyterm-test-source` and `anyterm-test-target`. `cli.tape` finds the demo tasks by name, so it needs no ids; it needs `demo-move-alpha` and `demo-move-beta` to be active in the source space.
- `cli.tape` runs `anyherd list` filtered to the source space, and a `move --dry-run`. It writes nothing. Do not add a `--confirm` run.
- `tui.tape` browses, filters, selects, opens the move review and cancels it with Escape, then quits. It writes nothing.
- `move.tape` is the complete move in the terminal app. It **writes**: it copies two demo tasks to the target and archives the originals into the source Bin ("Move and bin"). It needs two active tasks named `demo-move-alpha` and `demo-move-beta` in the source space. A run archives them, so a second run finds none until you make new ones. Afterwards, restore the originals from the source Bin and delete the copies in the target. Do this after every run, before the next recording.

## Rules

- Record only against the scratch spaces. Hard rule 1 in `CLAUDE.md` applies to demos too.
- Before you commit a new GIF, check it for names, notes, ids or other data that are not scratch fixtures.
- Recordings show the app as it is. If a UI change makes one stale, record it again.
