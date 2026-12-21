# ADR-0001: Workspace layout and dependency direction

- Status: Accepted
- Date: not recorded (decided while building M1)
- Deciders: user (design), recorded while building M1
- Design sections: 2
- Supersedes: none

## Context

anyterm reads and changes an Anytype instance from a terminal UI and a command
line. The move logic must be testable without a backend, and the UI must never
talk to Anytype directly. CLAUDE.md hard rule 4 keeps IO out of `core`, `update`
and `render`.

## Decision

- The workspace has four library crates and one binary, in this layout:
  - `crates/core` (package `anyterm-core`): domain types, the filter language, the
    move planner. Pure, no IO.
  - `crates/backend` (package `anyterm-backend`): the `Backend` trait and the HTTP
    implementation.
  - `crates/move` (package `anyterm-move`): the move executor, the move log and the
    backup. The directory is `move` in the design; the package is `anyterm-move`
    because `move` is a Rust keyword.
  - `crates/tui` (package `anyterm-tui`): the ratatui application.
  - `bin/anyterm` (package `anyterm`): `main.rs`, config, logging, the command line.
- Package names are `anyterm-*`, because the plain name `core` clashes with
  Rust's built-in `core` crate.
- Dependencies point one way: `tui -> move -> backend -> core`. `core` depends on
  no internal crate. The binary may depend on all of them.
- Errors: `thiserror` in the library crates, `anyhow` in the binary (ADR-0024).

## Consequences

- A planner or filter change is tested in `core` with no backend.
- `scripts/check_architecture.py` enforces the allowed edges for normal and dev
  dependencies, and the forbidden external crates for `core` and `tui` (ADR-0022).
- A new crate needs a row in `ALLOWED` in that script and a section here.

## Alternatives considered

- A single crate with modules. Rejected: it would let the UI reach the backend
  directly, and the layering rule would be a convention only.
- Names without the `anyterm-` prefix. Rejected: `core` collides with the standard
  library crate.

## Verification

- `cargo build --workspace`; `scripts/check_architecture.py` on every run of
  `scripts/check.ps1`.
