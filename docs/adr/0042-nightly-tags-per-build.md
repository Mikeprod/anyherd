# ADR-0042: Each nightly is published under its own tag

- Status: Accepted
- Date: 2026-12-23
- Deciders: user
- Design sections: 10
- Supersedes: none (amends the nightly part of ADR-0039)

## Context

ADR-0039 has the nightly workflow replace a rolling `nightly` pre-release: it deletes the release with its tag and recreates both on the new commit. The repository enforces immutable releases and tags, so a tag cannot be deleted, recreated or moved once published. Under that rule the delete and the recreate fail, and the nightly cannot be updated at all.

## Decision

- Each nightly is a new pre-release tagged `nightly-<date>-<sha7>`, where `<date>` is the UTC date of the run and `<sha7>` is the first seven characters of the commit. The tag points at that commit and is never moved.
- The workflow never deletes or overwrites a release. If a release with the tag for this commit already exists, the run publishes nothing and succeeds.
- The newest previous nightly is the one with the latest creation time among the releases whose tag starts with `nightly-`. The run is skipped when that nightly's commit is this commit, or when every change since it is under `docs/`, `.github/` or a root `*.md` file.
- The newest 10 nightlies are kept. Older ones are deleted with their tags. A failed delete is a warning, not a failed run.
- Pre-release tags such as `nightly-…` do not match the `v*.*.*` pattern of the release workflow, so they never start a release.

## Consequences

- Nightly tags accumulate on the repository until pruning removes them. At most 10 are kept, so the releases page holds at most 10 nightlies.
- A user who wants the latest nightly opens the releases list and takes the first `nightly-` entry. The tag name changes each day, so a link to one nightly does not stay current.
- The skip rule reads the commit from the tag name, so the tag name must keep its form. Changing the format needs a new record.
- The `nightly` release from before this record is removed by hand once the first `nightly-` release has built successfully.
- Deleting a tag under the immutable tag rule may be refused. If it is, the prune step warns and the old tags stay until they are removed by hand. The prune step has not yet run against more than 10 nightlies, so this is still unexercised.

## Alternatives considered

- **A moving `nightly` tag or release.** Rejected: immutable releases and tags forbid moving or recreating it.
- **Date-only tags, `nightly-<date>`.** Rejected: a second run on the same day from a new commit would collide with the first.
- **Commit-only tags, `nightly-<sha7>`.** Rejected: the date makes the list readable without opening each release.
- **Workflow artifacts instead of releases.** Rejected: they have no stable download page, and they expire.

## Verification

- The nightly workflow ran on GitHub on 2026-12-24 (run 51565016883) and published `nightly-2026-12-24-690452f`, with all build and publish jobs succeeding.
- The pruning of tags beyond the newest 10 has not yet been exercised, because only one `nightly-` release exists. It is the part most likely to need adjusting.
- The old `nightly` release from before this record is still listed and is removed by hand.

## History

- 2026-12-23: recorded. Amends the nightly part of ADR-0039.
- 2026-12-24: verification status updated after the first real nightly run.
