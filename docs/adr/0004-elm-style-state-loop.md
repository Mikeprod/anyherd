# ADR-0004: Elm-style state and update loop

- Status: Accepted
- Date: not recorded (decided before M1)
- Deciders: user (design)
- Design sections: 6
- Supersedes: none

## Context

The TUI has many modal flows (review, copy, approval, bulk edit, Bin, log). They
must be testable without a terminal or a backend, and a slow backend call must not
freeze the screen.

## Decision

- One `AppState`, one `Msg` enum, and one pure function
  `update(state, msg) -> (state, Vec<Cmd>)`.
- Side effects run as `Cmd`s on tokio tasks. Their results come back as `Msg`s over
  a channel.
- `render` is a pure function of the state.
- No IO in `update` or `render`. `crates/tui/src/runtime/` is the only module that
  performs IO (terminal, input events and backend calls).
- Tests call `update` directly with synthetic messages. `render` is snapshot-tested
  with ratatui's `TestBackend` and `insta`, with snapshot files beside their test
  module in `crates/tui/src/render/tests/snapshots/`.
- Command execution is split from its routing: `runtime::perform` runs one `Cmd`
  and returns the `Msg`. The live tests drive the same function.

## Consequences

- A new screen is a state field, a set of `Msg`s and `Cmd`s, and a pure render
  function. Its IO lives in `runtime`.
- Keys are routed by `update::keys::on_key`, which checks open overlays first
  (`on_modal_key`) and then the list (`on_list_key`). The order of those checks is
  behaviour and is tested.

## Alternatives considered

- Direct mutation from event handlers. Rejected: the flows would need a terminal to
  test.

## Verification

- `update` unit tests in `crates/tui/src/update/tests/` and per-flow test modules.
- Render snapshots in `crates/tui/src/render/tests/`.
