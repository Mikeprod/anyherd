# ADR-0036: One clippy step covers all targets

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 10 (testing and local checks)
- Supersedes: the two clippy steps of ADR-0022; its other checks stand

## Context

The local checks ran clippy twice. The first run covered library and binary code with
`-D warnings`. The second covered all targets, with five lints allowed (`unwrap_used`,
`expect_used`, `panic`, `dbg_macro`, `todo`, `too_many_lines` for test code). Those
allowances let the test targets pass while the lints stayed on for production code.

The test code now meets the workspace lints without the allowances. Its helpers return
`Result` and its long scenarios are split into named functions. The only remaining
test exemption is `clippy.toml`, which lets unit tests inside `#[test]` functions and
`cfg(test)` modules unwrap, expect and panic.

## Decision

`scripts/check.ps1` and `scripts/check.sh` run one clippy step:
`cargo clippy --workspace --all-targets -- -D warnings`, with no `-A` allowances. The
workspace lints in `Cargo.toml` apply to every target. `clippy.toml` keeps its test
exemptions for unit tests.

## Consequences

- One clippy run checks the same lints for library, binary and test code.
- A test helper outside a `#[test]` function that unwraps or panics fails the check, and
  must return a `Result` instead.
- A test that needs more than the line limit is split into helper functions.
