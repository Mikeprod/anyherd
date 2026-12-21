# ADR-0003: Approved dependencies

- Status: Accepted
- Date: not recorded for the initial list; 2026-12-17 (toml_edit)
- Deciders: user
- Design sections: 2
- Supersedes: none

## Context

CLAUDE.md rule 7 forbids adding a dependency that is not on the approved list
without asking. The list keeps the supply chain and the build small, and it records
who decided each crate.

## Decision

Approved crates, and what each is for:

- `ratatui`, `crossterm`: the terminal UI.
- `tokio`: async runtime for the backend and the event loop.
- `reqwest` (rustls, no default features): the HTTP client.
- `serde`, `serde_json`: API payloads and the move log.
- `toml`: the configuration file.
- `toml_edit`: writes the configuration file while keeping its comments. Added
  2026-12-17, approved by the user, for `anyterm profile add|default|remove`.
- `clap`: the command line.
- `thiserror` in libraries, `anyhow` in the binary (ADR-0024).
- `tracing`: logging, with the API key redacted (ADR-0020).
- `directories`: the XDG config, data and state paths.
- `insta`: snapshot tests (dev dependency).

The `anytype` crate is not used (ADR-0002).

Any other crate needs the user's approval first. Adding one without it is a
change to this record, not just to `Cargo.toml`.

## Consequences

- `Cargo.toml` at the root lists the approved versions under
  `[workspace.dependencies]`, and member crates inherit them.
- The dependency list in this record and the workspace file must match. Review
  checks that when a dependency is added.

## Alternatives considered

- Allowing any crate with review. Rejected by the user: the list is a deliberate
  control.

## Verification

- Review. Adding a crate without an update to this record is a review failure.
