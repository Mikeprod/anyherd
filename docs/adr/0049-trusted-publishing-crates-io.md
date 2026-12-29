# ADR-0049: Publish the crates with trusted publishing

- Status: Accepted
- Date: 2026-12-29
- Deciders: user
- Design sections: 10
- Supersedes: part of ADR-0039 (the `CARGO_REGISTRY_TOKEN` secret in the crates job). The rest of ADR-0039 still holds.

## Context

ADR-0039 publishes the six crates with the `CARGO_REGISTRY_TOKEN` secret, a long-lived token. It did not choose trusted publishing for the first release, because each crate had to exist on crates.io before its trusted publisher could be set. That is no longer true: `anyherd` and its five crates are on crates.io (the latest is 0.2.1, checked 2026-12-29).

Issue #31 asks for the crates to publish with short-lived trusted publishing and for the stored token to be removed. `docs/adr/0039-release-pipeline.md` and `docs/RELEASE.md` still describe the token.

## Decision

- The crates job in `.github/workflows/release.yml` exchanges the workflow's OIDC token for a short-lived crates.io token with `rust-lang/crates-io-auth-action`, pinned to a commit SHA with its version in a comment, as every action is pinned (ADR-0046 and the pinning rule in CLAUDE.md).
- The job sets `permissions: id-token: write` and `contents: read`. No other job gets `id-token: write` for crates.io.
- The publish step reads the token from that action's output. It does not read `secrets.CARGO_REGISTRY_TOKEN`.
- Each of the six crates (`anyherd-core`, `anyherd-backend`, `anyherd-move`, `anyherd-cli`, `anyherd-tui`, `anyherd`) has a trusted publisher on crates.io for the repository `Mikeprod/anyherd`, the workflow `release.yml` and the environment `crates-io`.
- The owner has enabled "Require trusted publishing for all new versions" on the crates, so crates.io rejects a publish with an API token.
- The publish order, the skip for versions already on crates.io, the hyphen rule for pre-release tags and the approval in the `crates-io` environment do not change.
- The `CARGO_REGISTRY_TOKEN` secret is deleted from the repository and the `crates-io` environment after the first release published this way succeeds.

## Consequences

- No long-lived crates.io token is stored in GitHub.
- The crates job depends on the trusted publishers being set on crates.io for all six crates. If one is missing or names a different workflow or environment, the auth step fails before any crate is uploaded.
- All six crates already exist on crates.io, so no first version needs a token. A new crate is not covered by this record. It cannot have a trusted publisher until it exists, so its first version needs a token, and that needs its own decision when the crate is added.
- `docs/adr/0039-release-pipeline.md` (its crates.io bullet and its "Trusted Publishing" alternative), `docs/RELEASE.md` (the crates job description) and `docs/DESIGN.md` section 10 must be updated in the same change as the workflow.
- The pre-release tags and the approval gate are not affected, so a pre-release check of the workflow cannot exercise the crates job.

## Alternatives considered

- **Keep the token.** Rejected: it is a long-lived secret, and issue #31 asks for it to be removed.
- **Rotate the token on a schedule.** Rejected: it still stores a secret that can be read from the repository settings, and the rotation would be a manual step.
- **Publish from a local machine.** Rejected: it moves the publish out of the approved workflow and the approval gate that ADR-0039 relies on.

## Verification

Not run yet. Before accepting this record:

- The six trusted publishers are set on crates.io by the owner. Not complete at acceptance; the owner confirms when all six are set.
- The next release tag without a hyphen runs the crates job. Until then, the auth step has not run against crates.io.

## History

- 2026-12-29: drafted as Proposed. Supersedes the token part of ADR-0039.
- 2026-12-29: accepted by the owner. The owner sets the trusted publishers on crates.io.
