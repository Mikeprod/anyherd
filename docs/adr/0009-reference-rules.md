# ADR-0009: Where a Reference is allowed

- Status: Accepted
- Date: 2026-12-07 (Reference kept in the planner); 2026-12-12 (final rule); 2026-12-13 (body link as text; unreadable mention; mention and body link to one target); 2026-12-15 (body link to an object in neither space); 2026-12-18 (object deleted for good; CLI aligned)
- Deciders: user
- Design sections: 7 (step 2)
- Open questions: 9
- Supersedes: none

## Context

A Reference keeps a link from the copy to an object that stays where it is. The
Anytype API refuses a link from an object in one space to an object in another
(API-NOTES, "Cross-space, live"). A copy may therefore keep a Reference only where
the link can still resolve.

## Decision

A Reference is allowed only where the link and its target can stay in one space.

- **Mention.** A mention may keep a Reference, to an object in the source or in
  another space. The copy writes the mention as plain text, with no mention to the
  original. A `<mention>` to an object the target cannot resolve makes every later
  edit of the copy fail with 422 (API-NOTES, "Reference mention, live").
- **Body `link` block.** A body link may keep a Reference. The copy writes it as a
  text link, `[text](anytype://object?objectId=ID&spaceId=SOURCE)`, which the API accepts
  across spaces. The copy keeps no block, so the link's card style is lost.
- **Property link.** A property link may not keep a Reference. The review offers Move
  or Drop for it, never Reference.
- **Body link to an object in neither space.** The object may be in a space the token
  does not select. Move and Reference are refused. The only choice is Drop, and the
  link keeps its text as plain text. The setup does not stop.
- **Link to an object deleted for good.** The source answers 410, so no space holds it.
  A mention or body link to it is decided Drop by the setup without a question, and the
  log records the drop. A property link to it still stops the setup, because neither
  Move nor Drop can read it. The CLI makes the same decisions.
- **Unreadable mention target.** A mention to an object the source cannot answer (404)
  is decided Reference by the setup, and its row cannot be moved (Move is greyed out:
  the object cannot be read to copy it). The copy keeps the mention pointing at the same
  id, which is right whether the object is in the target or in another space.
- **Mention and body link to one target.** Both are kept. A missing link target, mention
  or body link, is read from the target space first: found there, it is already in
  place. Missing from both, a mention keeps a Reference, and a body link stops the setup
  with a notice. A Reference for a body link to an object in the source is not built,
  since the API refuses a `link` block across spaces. It stays Move or Drop.
- The suggestion is Move for every dependency except a template (ADR-0014). Reference
  is offered only when the planner's `reference_allowed` is true, which holds only when
  every moved object names the dependency as a mention (`crates/core/src/plan/types.rs`).

## Consequences

- Reference is a mention-only choice in practice. The review offers it only where the
  rule allows it.
- A mention written as plain text loses its link. The move log records it as `drop`.

## Alternatives considered

- Keeping a `link` block across spaces. Refused by the API.
- Keeping a property link across spaces. Not possible: a property cannot hold a link
  across spaces.

## Verification

- `crates/move/tests/live_decisions.rs` (`a_copy_with_a_reference_mention_accepts_a_later_edit`).
- `crates/tui/src/move_flow/tests.rs` (setup), `crates/core/src/plan/` and
  `crates/move/src/exec/tests/plan_read_tests.rs` (planner).
- `crates/tui/src/review/tests/answer_tests.rs` (unreadable mention).
