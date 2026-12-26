## What and why

<!-- What changes, and the problem it solves. Link the issue if there is one. -->

## Checks

- [ ] `cargo fmt --all --check` passes
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings` passes
- [ ] `cargo test --workspace --locked` passes
- [ ] `python3 -I scripts/checks/check_modules_map.py` passes (new modules are listed in `docs/MODULES.md`)
- [ ] Every commit is signed off (`git commit -s`)

## Docs and changelog

- [ ] `CHANGELOG.md` has an entry under `[Unreleased]`, or this PR has the `no-changelog` label
- [ ] User docs in `docs/user/` (and `README.md` if it applies) describe any new key, flag, config key or message
- [ ] `docs/DESIGN.md` is updated if a design decision changed, and the commit message says so

## Notes for the reviewer

<!-- Anything unverified, anything that needs a live Anytype run, or anything you are unsure about. -->
