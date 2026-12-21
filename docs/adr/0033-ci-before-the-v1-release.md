# ADR-0033: CI and the release workflows merge before the v1 release

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 1 (non-goals), 10
- Supersedes: none (amends the timing rule of ADR-0022, "No CI/CD until after v1")

## Context

ADR-0022 kept CI and CD out of v1: the CI and release work was not to be merged until
after the release. On 2026-12-20 the user decided that this work is the last to merge into
`main` before the v1 release.

That work held 11 commits that `main` did not have: the CI and tag-triggered release
workflows, the MIT licence and package metadata, the contribution guide, security policy and
templates, the changelog entry rule, the DCO and licence checks, the Conventional Commits
checks, the release scripts, and the v1 changelog entries. `main` had 47 commits that the
work did not have.

A test merge (`git merge-tree`, nothing written to any branch) conflicts in three files:
`CLAUDE.md`, `README.md` and `docs/DESIGN.md`.

## Decision

- **CI and the release workflows are part of v1.** The CI and release work is merged into
  `main` before the v1 release tag is made, and the release is cut from `main` after the merge.
- **The live tests stay outside CI.** They need the scratch spaces and a running Anytype
  instance (ADR-0022, Consequences). CI runs the local checks; the live tests run on the
  user's request.
- **The conflicts are settled at the merge.** Each of the three files keeps what that work
  adds and what `main` has since changed. The merge is a separate step, recorded in
  ROADMAP.md when done.

## Consequences

- ADR-0022 keeps its testing layers and its local checks. Only its "no CI before v1" rule is
  replaced by this record.
- `docs/DESIGN.md` section 1 (non-goals) and section 10 describe CI as after v1. They change
  in the merge commit, with the conflict resolution.
- The V1 "Branch merge" row stays In progress until the merge is done. Nothing else is left
  for V1 on the branch list.
- The release has a dependency on the merge: the v1 tag waits for it.

## Alternatives considered

- Merge the branch after v1, as ADR-0022 said. Rejected by the user on 2026-12-20.
- Merge the branch now, before the other V1 items close. Not chosen: the branch goes in as
  the last step, so the release is cut from the state the user has checked.

## Verification

- Not yet. The merge has not been made. The test merge found the three conflicts listed above.
- After the merge: `scripts/check.ps1` passes on `main`, and the CI workflows run on a pull
  request or a tag before the v1 release.

## History

- 2026-12-20: recorded. Amends ADR-0022's timing rule.
