# ADR-0008: Move planning and review

- Status: Accepted
- Date: not recorded for the planner shape (M4); the review keys and the setup were built in M4
- Deciders: user
- Design sections: 7 (steps 1 to 3)
- Milestones: [M4](../ROADMAP.md#milestones)
- Open questions: 8
- Supersedes: none

## Context

A move must show the user every object it will copy and every dependency it finds,
before anything is written. The planner must be testable with no backend, so that
the decisions are reviewed in one place and the executor only follows the plan.

## Decision

- The planner (`anyterm_core::plan`) is pure. It never performs IO. The executor
  (`anyterm_move`) is separate and runs a plan against a `Backend`.
- The planner takes a `Graph` of nodes (space, type key, outgoing references) that the
  caller fills. A reference to an object not in the graph goes to `needs_fetch`. The
  caller reads it and plans again.
- Explicit decisions override the `MissingPolicy` (`ask`, `move`, `reference`, `drop`).
  The terminal app and the command line both use `ask`. No setting changes it.
- Under `ask`, an undecided dependency is `pending` with a suggestion. The suggestion
  is Move for every dependency, except a template, which has no default (ADR-0014).
  Reference is offered only where ADR-0009 allows it.
- A root already in the target is kept and does not count as a source. A selection
  where every root is in the target is an error. Roots are always moved, so a
  decision on a root is ignored.
- Each dependency records how it is linked (property with its key, mention, body link
  or collection member). The review keeps the reason in the data, but does not show it
  in the rows, to keep them short. It can be shown later.
- Setup (`tui::move_flow`): `m` opens a target picker. Enter reads the selected objects
  in the source space, then reads the links the planner reports as `needs_fetch`, round
  by round, until nothing is missing. Then the review opens. A link to an object that
  no opened space can read is handled by ADR-0009.
- The review screen lists the selected objects, then the undecided and answered
  dependencies with their suggestion. `m`, `r`, `d` answer the highlighted row (Move,
  Reference, Drop). `M`, `R`, `D` answer every undecided row. `u` unselects a selected
  object or takes back an answer. `U` takes back every answer on a dependency. `j` and
  `k` move, and `esc` closes. Each answer re-plans. A selected object ignores `m`, `r`
  and `d`. Enter opens the step 0 approval (ADR-0010) when a type must be created.
- Objects still being read show only as a count, "to fetch N".
- Drops counted in the review: links the user answered Drop are `drop N`; links
  dropped because the object is in the Bin are `in Bin N` (ADR-0007).

## Consequences

- Every decision is made on the review screen before the first write.
- The planner's tests use an in-memory graph; the setup's tests use synthetic replies.
  The setup has not been run live as a whole. Its parts are covered by the live move
  tests (ROADMAP).

## Alternatives considered

- Planning inside the executor. Rejected: the review would need the executor's IO.

## Verification

- `crates/core/src/plan/` tests (cycles, already in target, decisions, re-plan).
- `crates/tui/src/review/tests/` and `crates/tui/src/move_flow/tests.rs`.

## History

- 2026-12-25: the planned setting `[move] default_on_missing_dependency` is dropped (user). It was
  never read by the code. Both apps always ask.
