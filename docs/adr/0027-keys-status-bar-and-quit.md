# ADR-0027: Key scope, status bar and quit

- Status: Accepted
- Date: 2026-12-11 (open points raised); 2026-12-12 (status bar layout; the advanced ID view dropped); 2026-12-13 (Ctrl+C does nothing; Ctrl+Q on the main list only)
- Deciders: user
- Design sections: 5
- Open questions: 14, 17
- Supersedes: none

## Context

The key layout is the first thing a user learns. The keys decided here shape how the
status bar and the help window read. Some choices were open for a while, and some came
from a view that no longer exists.

## Decision

- **Quit** is Ctrl+Q, on the main list only. A plain `q` does nothing on the list and shows
  a hint. Ctrl+C does nothing (2026-12-13).
- **Status bar.** The actions are on the left and the object count is on the right, as in a
  spreadsheet. Only `?=help` is on the bar. Quit is in the help window. The layout was
  decided on 2026-12-12 and is open to challenge (see Open points).
- **Space in the panes.** In Objects, `space` toggles the selection of the highlighted
  object. In Types, it filters by the highlighted type. In Spaces and Preview it does nothing.
  `a` selects all visible, and `A` clears the selection.
- **Advanced ID view dropped.** The quick-fix list asked for the advanced ID view to move
  off `A`. No such view exists, so the key needs no move (2026-12-12, user).

Open points (see the open question issues in the GitHub project):

- **Ctrl+Q inside modal screens** (help, copy, approval, bulk, Bin, log viewer). Decided
  2026-12-20: it does nothing there. See ADR-0029.
- **Copy screen confirm names the action**: decided 2026-12-20, the prompt says "move", "move for good" or "copy". See ADR-0030.
- **Status bar layout** on a narrow window. Decided 2026-12-20: the count stays, and the actions shorten first. See ADR-0032.

## Consequences

- Ctrl+Q is the only quit key, so a user who presses `q` is told how to quit.
- Changing the status bar means changing the help window too.

## Alternatives considered

- Quit on `q`. Rejected: a stray key would end the session.

## Verification

- Update tests for the keys in `crates/tui/src/update/tests/`; render snapshots of the status bar.
