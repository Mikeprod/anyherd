# live-test-author

Writes or changes live integration tests. Its prompt is in [agent.md](agent.md).

## Use when

A new live test is needed, or a live test must follow a changed flow.

## Inputs

- The existing live tests and the screens they drive.
- `docs/LIVE-TESTS.md` (the setup).

## Process

Writes the test, then checks that it compiles. Runs `cargo test --workspace --no-run` and `cargo test --workspace`.

## Output

Changes to live test files only.

## Check

The code compiles and the non-live tests pass. It never runs a live test, which the author runs by hand.
