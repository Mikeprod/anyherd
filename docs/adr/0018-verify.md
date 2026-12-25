# ADR-0018: Verify before any source is archived

- Status: Accepted
- Date: 2026-12-07 (verify runs once, after all copies); 2026-12-12 (values and body are compared, built)
- Deciders: user
- Design sections: 7 (step 8), 8
- Milestones: [M5](../ROADMAP.md#milestones)
- Open questions: 10, 13
- Supersedes: the first verify (2026-12-06), which checked only space, type key, name and references

## Context

An original is archived only after its copy verifies. If verify misses a wrong value or
a changed body, the original is archived and the copy is the only record. Verify must
therefore compare what the user sees, not only the structure.

## Decision

- Verify runs **once**, after all copies and link rewrites. It does not run per object. A
  per-object verify can be revisited if a live move shows a bad copy that the final verify
  catches too late.
- Verify re-reads the targets and checks:
  - space, type key and name;
  - references: links resolve, mentions and body links hit their targets;
  - property values: each moved value is compared exactly;
  - body: compared with `body_link::comparable`, trailing spaces ignored. A body with
    mentions is not compared, since it reads back flattened to names;
  - files: the bytes of the copy equal the source's;
  - collections: members in the source order, and the item count;
  - queries: the type and the filters.
- A mismatch stops the run before any archive, and the log records `passed: false`.
- Verify expects the mention and link targets (ADR-0012).

## Consequences

- Verify costs one read per copy after the writes. A move of many objects takes longer.
- A body with mentions is not compared. Its mention links are checked, but the body text is not,
  because it reads back flattened to names. The gap is stated here so it is not mistaken for a
  full check.

## Alternatives considered

- Structure-only verify, as first built. Rejected: a copy with wrong values would lose its
  original.
- Per-object verify. Not chosen yet; see the first bullet.

## Verification

- `crates/move/src/exec/tests/verify_content_tests.rs`. Not yet run live (ROADMAP).
