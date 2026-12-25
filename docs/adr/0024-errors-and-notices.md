# ADR-0024: Errors, notices and names in messages

- Status: Accepted
- Date: 2026-12-10 (notices stay until a key press); 2026-12-13 (the rule for repeated keys and the full wrapped text); names in errors decided with the planning items (2026-12-09)
- Deciders: user
- Design sections: 2
- Milestones: [M7](../ROADMAP.md#milestones)
- Supersedes: none

## Context

Errors reach the user as notices, and some name objects. An error that disappears before
the user reads it, or that shows IDs, is unhelpful. The library and binary error types also
need one convention.

## Decision

- **Error types.** `thiserror` in the library crates, `anyhow` in the binary (ADR-0001). The
  TUI library returns a typed `TuiError`.
- **Notices stay until a key is pressed.** A key press clears the notice before it is handled.
  A successful load does not clear it. The move log and backup rows are cleared by the next
  key press too, and a click on their paths does not clear them.
- **The same key that causes the same error shows it again.**
- **Full text, wrapped.** A notice is shown in full, wrapped, and does not blink. The status bar
  grows one row for each row of text. The move log is always on the bottom row, on its own line.
- **Names, not IDs, in user-facing errors.** An error that names an object shows its name,
  taken from the lookup the copy screen builds (ADR-0031). The move log keeps the ids.
- **Backend errors** reach the UI as `String`. They name no object, so they do not need to be
  typed for this rule (ADR-0031).
- A read error for an unreachable Anytype says so in plain words:
  "Cannot reach Anytype. Open the Anytype desktop app, then press [r] to reload."

## Consequences

- A notice can stay on screen until the user acts, which is the point.
- A key that fails again shows its error again, so repeated failures are visible.

## Alternatives considered

- Notices that clear on the next successful load. Rejected by the user on 2026-12-13: a
  notice could vanish before it was read.

## Verification

- `crates/tui/src/runtime/perform.rs` tests (unreachable text, other errors keep their text).
- Update tests for the notice rule in `crates/tui/src/update/tests/`.
