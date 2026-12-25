# ADR-0012: Links, mentions and relations in copies

- Status: Accepted
- Date: 2026-12-06 (mentions and the rewrite order); 2026-12-07 (relations stored as ids, answered live); 2026-12-10 (body links); 2026-12-13 (mentions and body links to one target)
- Deciders: user
- Design sections: 3, 7 (steps 2, 7)
- Milestones: [M5](../ROADMAP.md#milestones), [M5B](../ROADMAP.md#milestones)
- Open questions: 4
- Supersedes: none

## Context

An object can point at another object in three ways: an object-valued property, a
`link` block in its body, or an `<mention>` in its body text. Each must map to the copy
or be dropped, and the API has its own rules about which can cross a space.

## Decision

- **Where links are stored.** Relations are object ids inside `objects`-format
  properties. Body links are `link` blocks. Mentions are `<mention object_id="...">`
  markup in the body (API-NOTES, "Links, live"). Extraction is `backend::links`, and
  `Backend::object_mentions` and `Backend::object_body_links` read them. A
  `reference_keys` property list tells the planner which properties hold references.
- **Rewrite rules** (step 7), applied after the copies exist:
  - A link from a moved object to another moved object is rewritten to the copy's id.
  - A link from a moved object to an object that is not moved is removed (Drop), and
    logged.
  - A link from an object that stays in the source to a moved object cannot be rewritten,
    because the API refuses a link into another space. The link keeps pointing at the
    original, and that original is not deleted (ADR-0019).
- **Mentions.** A copy's markdown gets the markup back. A mention of a moved object points
  at its copy; copies are made in mention order, and a cycle of mentions is refused. A
  mention that stays in the source is a Reference (ADR-0009), logged as `kept_link`. A
  dropped mention stays as plain text, logged as `drop`. The copy writes mentions the
  planner found in the target as already in place.
- **Body links.** A body link is handled like a mention. A link to a moved object becomes
  a `link` block to its copy, written by `Backend::place_body_link` (same space only). A
  link to a dropped object is skipped and logged as `drop`. A link to an object already in
  the target keeps its id. A link that would keep a source object refuses the run before
  any write, since the API refuses cross-space links.
- **Placement.** The source's markdown export writes each body link as a markdown link to
  the source object. `body_link::mark` marks those links when the source is read
  (`input::read_copyable`), and `body_link::place` resolves them in the copy. A link to a
  dropped object keeps its text as plain text. A link to a moved or kept object becomes a
  link block where its link was. The copy is made with a placeholder paragraph
  `ANYTERM-BODY-LINK-<n>` in that place, and `place_body_link` inserts the link block before
  it and deletes the placeholder in one edit (API-NOTES, "Block order, live"). A link the
  body does not show in place goes at the end, so it is not lost.
- A rerun does not add a second block for a link the copy already holds.
- Verify expects the mention and link targets (ADR-0018).

## Consequences

- The move log has a `kept_link`, `link_rewrite` or `drop` record for each rule above.
- A body with mentions is not compared exactly in verify, because it reads back
  flattened to names (ADR-0018).

## Alternatives considered

- Writing body links as markdown only. Rejected: a text link loses its card style, and a
  block link is what the source had when it was not cross-space.

## Verification

- `crates/move/tests/live_body_link.rs`, `live_mention.rs` (ignored).
- Unit: `crates/core/src/body_link.rs` tests, `crates/move/src/exec/tests/mention_tests.rs`.
