# anyherd-tui

The terminal UI. Design: [DESIGN.md](DESIGN.md) (sections 5 and 6). Modules: [MODULES.md](MODULES.md).

## Rules

- `update` and `render` are pure. Side effects are `Cmd`s, and their results come back as `Msg`s (ADR-0004). IO is only in `runtime`.
- No HTTP client in the normal dependencies. Go through the `Backend` trait.
- Every bulk screen keeps the dry run and the typed-count gate (root hard rule 3, ADR-0020).
- Key names come from `render/help.rs` and the key handlers. Update the user docs in the same change when a key changes.
- After an intentional UI change, run `cargo insta review`. Snapshots are in `render/tests/snapshots/`.
- Depends on `move`, `backend` and `core`.
