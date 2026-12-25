# ADR-0011: Object copies: new ids, block bodies, reuse and duplicates

- Status: Accepted
- Date: 2026-12-06 (new id, confirmed live); 2026-12-07 (block structure checked; user confirmed the id rule in writing); 2026-12-14 (block copy decided); 2026-12-10 and 2026-12-12 (duplicates and reuse as built)
- Deciders: user
- Design sections: 7 (steps 4 and 7)
- Milestones: [M5](../ROADMAP.md#milestones)
- Open questions: 1
- Supersedes: none

## Context

A move copies each object to the target. The first question was whether the API
keeps IDs on copy (question 1). The second was how to copy a body without losing its
structure. The third was what to do when the target already has an object like the
one being copied.

## Decision

- **New ids.** A copy gets a new id. A client-supplied id is ignored on create, and
  no copy route exists in the spec. A re-uploaded file gets a new id too. The link rules
  of ADR-0012 use the mapping from old id to new id. The HTTP backend is the plan.
- **Create.** Each object is created with `template: "none"`, so the type's default
  template is not applied to the copy. Its scalar properties are set on create.
- **Body as blocks.** The body is written block by block, not as markdown. The copy is
  created with no body, then each source block is written in order (`Backend::write_blocks`,
  `exec/markdown_copy.rs` `copy_blocks`). A markdown body merged consecutive lines, so the
  copy had fewer blocks than the source. Headings, lists, code, quotes and dividers keep
  their kind, as read. Markdown round trips were checked on a body with a heading, bold,
  a link, a nested and a numbered list, a fenced code block, a blockquote and a rule
  (API-NOTES, "Block structure, live"). Copies built from the source's own block tree
  (link blocks, custom blocks, files) are covered by ADR-0012 and ADR-0013.
- **The log first.** Each `old_id -> new_id` is written to the move log before the write
  that uses it (ADR-0016).
- **Reuse.** An object already in the target with the same name, type, moved property
  values and body is reused, not created, and logged as `reuse`. The match is by content.
  A body with mentions is not matched and is created as before. Rollback never deletes
  a reused object. The body comparison leaves out object links, placeholders and blank
  lines (`body_link::comparable`), and trailing spaces are ignored.
- **Duplicates.** If the target has objects with the same name and type that are not
  equal to the copy, each moved object is a duplicate. The copy screen lists the
  duplicates before the count. The run refuses to create a copy of one until the user
  presses `c` (copy anyway) or `h` (hold it out, as with a refused type). `v` shows the
  comparison: the moved values that differ from each matching object, and the body lines
  that differ. The check reads the target before any write.
- **Progress.** Reused objects count toward the progress total ("Copied N of M objects").
  Progress is reported per write; the link rewrite and the verify run once after the last
  write.

## Consequences

- A copy's id is never the source's, so every link rule must rewrite through the map.
- The duplicate check reads the target before anything is written, so a late duplicate
  cannot appear mid-run.

## Alternatives considered

- Preserving ids with a gRPC backend. Not needed: the API route works with new ids, and
  the link rules handle the mapping (ADR-0002).
- Writing bodies as markdown. Rejected: it merged lines and lost blocks.

## Verification

- `crates/move/src/exec/` tests with `FakeBackend`; live: `live_kinds.rs`,
  `live_reuse.rs`, `crates/move/tests/live_move.rs` (ignored).
