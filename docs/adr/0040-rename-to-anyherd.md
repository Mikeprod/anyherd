# ADR-0040: The project is named anyherd, with no migration code

- Status: Accepted
- Date: 2026-12-23
- Deciders: user
- Design sections: 1, 2, 9
- Supersedes: none. ADR-0021 (configuration) and ADR-0038 (scratch spaces) still hold, with the new names below

## Context

The project was called anyterm. An SSH client already uses that name. `anyherd` had no
exact match on crates.io, npm, PyPI, Homebrew or the AUR on 2026-12-22, and all six
crate names were free. The `anyterm` crate had one download, so few people, if any,
other than the maintainer have settings to carry over.

## Decision

- The command, the six crates, the `ANYTERM_*` variables, the configuration folder, the
  data folder and the name sent to Anytype when pairing all change to `anyherd`.
- anyherd does not read the old folders or variables, and it does not move them. The
  user moves the folders once, with the commands in `docs/user/install-and-pair.md`,
  "Coming from anyterm".
- Superseded in part by ADR-0041: the scratch space names now default to `anyherd-test-*`.
- The scratch spaces (`anyterm-test-source`, `anyterm-test-target`) and the fixture
  objects in them (`anyterm-fixture-*`) keep their names. They are data in Anytype, and
  the scripts and tests find them by name.
- Earlier decision records, `docs/STATUS-LOG.md` and released changelog sections keep
  the old name, because they record what was true then.
- The first version published as anyherd is above 0.1.0, because the `v0.1.0` tag is
  locked on GitHub.

## Consequences

- There is no compatibility code to test or to remove later.
- A user who starts anyherd before moving the folders gets a new configuration file and
  is asked to pair. Nothing is lost: the old folders stay where they were.
- Old move logs and backups are not listed until their folder is moved.
- Renaming the scratch spaces or the fixtures later means changing the scripts, the live
  tests and the objects in Anytype together.

## Alternatives considered

- **Move the old folders automatically on the first run.** Rejected: code and tests to
  keep, for what is probably one user.
- **Read the old folders when the new ones are missing.** Rejected for the same reason,
  and it leaves the data in two places.

## Verification

- The unit and snapshot tests use the new names.
- Not yet run: the live tests, and a pairing with the desktop app under the new name.

## History

- 2026-12-23: recorded.
