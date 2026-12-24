# ADR-0043: Release binaries are stripped and built with thin LTO

- Status: Accepted
- Date: 2026-12-24
- Deciders: user
- Design sections: 10
- Supersedes: none

## Context

The shipped binaries are built with `cargo build --release`: the release workflow, the nightly workflow and `cargo install anyherd` all use it. The workspace `Cargo.toml` had no `[profile.*]` section, so these builds used Cargo's default release profile. That profile keeps the symbol table and does not run link-time optimisation.

Measured on Windows x86_64 with the anyherd 0.2.0 sources, the release binary was 10,187,264 bytes with the default profile. The question was whether a release binary should carry the symbol table and whether the build should spend time on LTO for a smaller result.

## Decision

- The workspace `Cargo.toml` sets `[profile.release]` with `strip = true`, `lto = "thin"` and `codegen-units = 1`.
- These settings apply to every release build, including the binaries in the release and nightly workflows and to `cargo install`.
- The `dev` and `test` profiles are unchanged, so debug builds and the test suite keep their symbols and speed.
- `panic` stays `unwind`, so behaviour on a panic does not change.

## Consequences

- The release binary is smaller: 7,476,736 bytes with these settings, about 27% less than the default.
- Release builds take longer, because LTO and a single codegen unit are slower to compile. The release and nightly jobs take more time, and a `cargo install` takes longer too.
- Stripped binaries have no function names. A panic backtrace from a release binary shows addresses, not function names. A developer who needs names builds with `cargo build` (the dev profile) or runs `cargo build --release` with `CARGO_PROFILE_RELEASE_STRIP=false`.
- A change to the release profile needs a new record or an update to this one.

## Alternatives considered

- **Keep the default profile.** Rejected: the binaries are larger than needed, and the symbol table is shipped with them.
- **`lto = "fat"`.** Not chosen: it is slower to build than thin LTO, and the size gain over thin was not measured.
- **`panic = "abort"`.** Not chosen: it changes what happens on a panic (no unwinding, so no cleanup of the terminal state on panic unless the code handles it). This is a behaviour change that needs its own decision.
- **`opt-level = "s"` or `"z"`.** Not chosen: they trade speed for size, and the user did not ask for that.

## Verification

- Measured the release binary before and after the change on this machine, with the sizes above.
- `cargo build --release --locked -p anyherd` succeeds with the profile.
- `cargo package --workspace --locked` succeeds with the profile.
- The CI and release runs with the new profile have not run yet. The first nightly run after the change is the first real check of the build time.

## History

- 2026-12-24: recorded.
