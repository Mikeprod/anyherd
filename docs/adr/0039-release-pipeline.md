# ADR-0039: Release pipeline: crates.io, docs site, nightly and audit

- Status: Accepted
- Date: 2026-12-21
- Deciders: user
- Design sections: 1, 10
- Supersedes: none (amends the release part of ADR-0033)

## Context

ADR-0033 added CI and a tag-triggered release that builds binaries and creates a GitHub Release. Three things were still missing before the first release: a way to install from crates.io, a published copy of the docs, and checks that run on a schedule rather than only on a pull request. The crates were `publish = false`, had no crates.io metadata, and the inter-crate path dependencies had no version, which crates.io requires.

## Decision

- Publish six crates to crates.io in dependency order: `anyterm-core`, `anyterm-backend`, `anyterm-move`, `anyterm-cli`, `anyterm-tui`, `anyterm`. All share the workspace version. Each inter-crate path dependency also states that version. The release scripts and the tag check keep the five pins equal to the workspace version.
- The crates publish only for tags without a hyphen. The job waits for approval in the `crates-io` environment and publishes with trusted publishing, not a stored token (ADR-0049).
- Release binaries add Linux arm64 and a static Linux musl build. Intel macOS stays a cross-compile on the Apple silicon runner, because the macOS 13 runner image has been retired.
- Each release gets a CycloneDX software bill of materials and a GitHub build provenance attestation for every archive.
- The documentation site is built by `scripts/build_docs_site.py` with mdBook, with the rustdoc API reference under `api/`, and deployed to GitHub Pages from `main`. The site lists its pages by name, so a new page is added there on purpose.
- A nightly workflow builds `main` and replaces a rolling `nightly` pre-release. It is not a release and publishes nothing to crates.io.
- A weekly workflow runs `cargo deny` for advisories, bans and sources. The licence check stays on pull requests.
- Package managers (Homebrew, Scoop, winget) are not part of this decision. They are planned for a later release in the [GitHub milestones](https://github.com/Mikeprod/anyherd/milestones).

## Consequences

- A release now has two outward steps, the GitHub Release and the crates. A crate version cannot be deleted from crates.io, only yanked, so the approval gate sits before the crates job.
- Any change to the workspace version must also change the five pins. The release script and the tag check enforce this.
- The crates publish with their full manifests, so the `anyterm` binary crate depends on crates that must exist first. A failed crates run can leave a partial set published; `docs/RELEASE.md` says how to finish it.
- The docs site is built from `main` only. Releases do not have their own docs copy yet.
- `cargo-cyclonedx` is not used; the SBOM comes from `anchore/sbom-action`, which reads `Cargo.lock`. The tools are CI-only and are not Cargo dependencies, so the approved list in `docs/DESIGN.md` section 2 does not change.

## Alternatives considered

- **cargo-dist** would generate most of the release workflow. Rejected for now: it would replace the release scripts and the changelog-driven notes that ADR-0033 and `docs/RELEASE.md` rely on, and its configuration would need its own record.
- **release-plz** would automate versioning from commits. Rejected: the release is cut by hand from the changelog, and the repository's versioning rules depend on that.
- **Trusted Publishing for crates.io** avoids a long-lived token. Not chosen for the first release, because each crate must exist before its trusted publisher can be set. It can replace the token later per crate. Chosen by ADR-0049.
- **Versioned docs per release** would need a second site or a path per version. Deferred.
- **mdBook over docs/ in place** would need `docs/` to be the book source, which cannot link to files outside it. The staging copy in `target/docs-site` avoids changing the layout of `docs/`.

## Verification

- The workflows and `scripts/build_docs_site.py` have been checked for syntax only. The staging step, which copies `docs/` and writes the summary, has been run locally. mdBook and the workflows have not run.
- The first real checks are a `v0.1.0-rc.1` tag (exercises the build, provenance, SBOM and GitHub Release, and skips crates.io), then `main` for the docs and nightly jobs, and `audit.yml` on its first schedule or by `workflow_dispatch`.
- `docs/RELEASE.md` lists the steps that have not run yet.

## History

- 2026-12-21: recorded. Amends the release part of ADR-0033.
- 2026-12-29: the crates.io token part is superseded by ADR-0049. The rest of this record still holds.
