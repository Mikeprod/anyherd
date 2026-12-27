# Contributing to Anyherd

Thanks for helping. This guide covers what a pull request needs. The design is in [`docs/DESIGN.md`](docs/DESIGN.md), and [`docs/MODULES.md`](docs/MODULES.md) shows where code lives.

## Before you start

- For anything larger than a small fix, open an issue first so the approach can be agreed.
- Read the design's hard rules in [`CLAUDE.md`](CLAUDE.md). The most important: never touch a real Anytype space in tests, never delete source objects without a passing verify, and dry run is the default for bulk actions.
- Do not add a dependency unless it is on the approved list in [`docs/adr/0003-approved-dependencies.md`](docs/adr/0003-approved-dependencies.md). Ask first.
- Start every fix or feature on its own branch cut from the latest `main`. Do not commit on `main` directly.

## Set up and check your change

Once in each clone, turn on the local commit hooks. The commit-message hook adds the sign-off line (see Developer Certificate of Origin below) and rejects a commit whose subject is not Conventional Commits, before the commit is made. Set `user.name` and `user.email` first, because the sign-off line is taken from them:

```bash
git config core.hooksPath .githooks
```

Run the same checks as CI before you push:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
python3 -I scripts/checks/check_modules_map.py
python3 -I scripts/checks/check_commit_messages.py main..HEAD
```

Live integration tests (`#[ignore]`) need a running Anytype instance and a scratch space. They are not part of CI, and you do not need to run them for a pull request. See [`docs/LIVE-TESTS.md`](docs/LIVE-TESTS.md) if you want to.

If you change how the UI looks, run `cargo insta review` and commit the updated snapshots.

## Changelog

Any change a user would notice gets an entry under `## [Unreleased]` in [`CHANGELOG.md`](CHANGELOG.md), in the same pull request. Write it for a user of Anyherd. Docs-only, CI-only and internal refactors do not need one.

CI fails a pull request that does not change `CHANGELOG.md`. Add the `no-changelog` label if the change does not need an entry.

## Documentation

If your change adds or changes a key, flag, config key or message, update the user docs in `docs/user/` (and `README.md` if it applies) in the same pull request.

## Commit messages

Commit subjects follow [Conventional Commits](https://www.conventionalcommits.org/): `type(scope): description`.

- **Type:** one of `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, `ci`, `chore`.
- **Scope:** optional. The crate or area, in lower case: `feat(core): add filter parser`.
- **Breaking change:** put `!` after the type or scope (`feat(core)!: rename the key`), or add a `BREAKING CHANGE:` footer.
- **Description:** imperative mood, no full stop.
- **One logical change per commit.** A commit that changes a decision in `docs/DESIGN.md` says so in its body.
- Sign off and sign every commit (see below).
- Do not add a model name, a session link or an AI co-author trailer to a commit message or a pull request description.

CI checks the subject of every commit in a pull request (the **commit messages (Conventional Commits)** check), and every commit pushed to `main`. A subject that does not follow the rules fails the check. The commit type does not decide whether a changelog entry is needed: the change does, as described under Changelog above.

To run the check locally against your branch:

```bash
python3 -I scripts/checks/check_commit_messages.py main..HEAD
```

## Developer Certificate of Origin (DCO)

Anyherd uses the [Developer Certificate of Origin](https://developercertificate.org/) instead of a contributor licence agreement. By signing off, you certify that you wrote the change or have the right to submit it under the project's MIT licence.

Add the sign-off with `-s`:

```bash
git commit -s -m "feat(core): add filter parser"
```

This adds a line `Signed-off-by: Your Name <you@example.com>` to the commit message. On pull requests, the **sign-off (DCO)** CI check fails if any commit in the pull request lacks the sign-off. If you forgot, amend or rebase the commits with `git commit --amend -s` or `git rebase --signoff main`.

The commit-message hook adds the line itself when `user.name` and `user.email` are set, so `-s` is optional. A commit that already has the line gets no second copy.

## Signing commits

Sign every commit with your PGP key. Set it once in each clone:

```bash
git config commit.gpgsign true
git config user.signingkey <your key id>
```

The local hooks do not check signatures. The remote checks the signature on the commits of a pull request.

## Licence

Anyherd is released under the [MIT licence](LICENSE). Contributions are accepted under the same licence.

## Security issues

Do not open a public issue for a vulnerability. Follow [`SECURITY.md`](SECURITY.md).

## Code of conduct

Everyone taking part is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).
