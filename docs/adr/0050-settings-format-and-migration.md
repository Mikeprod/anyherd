# ADR-0050: Settings format version, defaults and migration

- Status: Accepted
- Date: 2026-12-29
- Deciders: user
- Design sections: 9
- Supersedes: the settings loading part of ADR-0021 (the code has no defaults, and any missing value stops Anyherd). The rest of ADR-0021 still holds, including the profiles and the file location.

## Context

Issue #32 asks for settings that survive upgrades. Today `config.toml` has no version, and any missing value stops Anyherd with an error (ADR-0021, 2026-12-19). So a release that adds a required setting stops every user who upgrades, and Anyherd cannot tell an old format from a broken file.

ADR-0021 rejected defaults in the code because a default that is wrong for the user's instance is a data-safety risk. That reason still holds for the values that choose the Anytype instance.

## Decision

**Version**

- The settings file has a `version` value. It is the only version value in the file. `config_version` is only the internal name in the code.
- A file without `version` has the 0.2.x format, which is version 1.
- `version` is a floating major version: 1 covers 1.1, 1.2 and so on. A settings change that is not breaking keeps the same version.
- A breaking change raises the version. The next part says which changes are breaking.
- A file with a version newer than Anyherd supports is refused with a clear message.

**Breaking changes**

- A settings change is breaking when a file that worked in the previous release would stop loading, or would load with a different meaning, unless the file is changed.
- These changes are breaking:
  - Removing a setting that Anyherd uses, or removing the support for a deprecated name or form.
  - Changing what an existing value means, or how profiles inherit it.
  - Adding a required setting that has no harmless default.
  - Changing where the settings are stored or their file format, such as a move to a database or from TOML to another format.
  - Changing the naming rule for key files (`key`, `key_<name>`), because Anyherd would no longer find the saved keys.
  - Changing a default that affects data safety.
- These changes are not breaking:
  - Renaming or moving a setting. Anyherd still reads the old name or place, and shows a deprecation warning that gives the new one.
  - Changing a value's type or accepted values, as long as Anyherd still reads the old form, with the same kind of warning. Old forms stay supported as far as possible. A change that cannot support the old form is breaking.
  - Adding an optional setting, or one with a harmless default.
  - Accepting an extra value, or making a required setting optional.
  - Changing any other default, including `api_version` with a release. The change goes in the changelog.
- When a file sets both the old and the new name of a setting, with different values, Anyherd stops with an error that names both. It does not choose one, because a wrong guess could reach the wrong Anytype instance.

**Defaults**

- A missing value loads with a default only where the default is harmless.
- Connection targets and key-file paths never get a default from this rule, so a default can never point at the wrong Anytype instance. A missing `url` is still an error. The naming rule of ADR-0021 for an unset `key_file` (`key`, or `key_<name>`) does not change.
- `prod` stays required.
- `api_version` has a default: the API version that the Anyherd release is built for (`2025-11-08` today).
- `kind` defaults to `"http"`, the only value Anyherd accepts (ADR-0002).
- Inheritance from `[backend]` stays as in ADR-0021. A value that is missing after inheritance is the one these rules apply to.
- Filling in a default happens in memory. It does not write the file.
- Anyherd warns the user when it uses a default. The warning names the table, the key and the default value, and shows the line to add to the settings file, with the file's path, to set the value. It appears at each start until the value is set.
- The command line prints the warning to stderr, so output for scripts (`--json`) does not change. The TUI shows it as a notice. It is also sent as a `tracing` event; no application log saves it yet (see History).

**Migration**

- Loading and migrating never overwrite an existing settings file. A migration first copies the old file, then writes a new file, and only with the user's approval.
- After a breaking change, Anyherd does not keep reading the old version. When it starts with a file in an older version, it asks the user to choose:
  - continue and migrate the file (recommended), or
  - keep the file and use an older Anyherd release that supports its version. Anyherd then stops, and the message names the last release that supports that version.
- Without an answer, nothing is migrated: the old file is kept and Anyherd stops with the same message.
- Each migration is logged. The user sees only the result.

**Scope**

- These rules cover every settings file, including the profiles used with `--profile` and a file named with `--config`.
- The move of the settings from Anyterm to Anyherd is not covered. It stays the manual step of ADR-0040, kept for reference, if a user started using Anyterm 0.1.0.

## Consequences

- A release can add a setting with a harmless default without stopping users who upgrade.
- Code that reads a deprecated name or form stays until a breaking change removes it, and needs a test.
- Each new setting needs a decision on whether its default is harmless.
- Each breaking change ships with a migration from the older versions, and Anyherd must know the last release that supports each older version.
- A user who upgrades sees a warning for each new setting until they add it to the file.
- Anyherd 0.2.x ignores values it does not know, so it does not refuse a newer file. Only releases that read `version` do.
- `anyherd profile add`, `default`, `prod` and `remove` still edit the file, because the user asks for that edit. They are not a migration.
- When this is built, `docs/DESIGN.md` section 9, `docs/user/config.md` and the comments in the first-run file (`NEW_CONFIG` in `crates/cli/src/config.rs`) must change in the same change. They still say that any missing value stops Anyherd.

## Open questions

- How scripts and the planned MCP server approve a migration (issue #210). Until this is decided, they cannot approve one: Anyherd stops with the message and leaves the file unchanged.

## Alternatives considered

- **Keep every value required (ADR-0021).** Rejected: each new setting would stop every user who upgrades.
- **A default for every missing value.** Rejected: a default connection target could point at the wrong Anytype instance, and a default `prod` could hide that an instance holds real data.
- **Keep reading old versions after a breaking change.** Rejected: the user chooses between migrating and an older release, so the code reads one version for normal use.
- **Migrate without asking.** Rejected: the settings file belongs to the user, and it changes only with their approval.

## Verification

- Version: the tests in `crates/cli/src/config/version.rs` cover a file without `version`, a bad value, a newer version refused before its values are read, and an older version.
- Defaults: the tests in `crates/cli/src/config.rs` cover a missing `kind` or `api_version` and its warning, profiles that inherit a default, and a missing `url` or `prod`.
- Renamed and moved settings: the tests in `crates/cli/src/config/moves.rs` cover an old name, both names with the same and with different values, and `default_profile` at the top of the file. The tests in `crates/cli/src/profile_edit.rs` cover where the key is written.
- Migration: the tests in `crates/cli/src/config/migrate/tests.rs` cover an approved migration, a refused one, no answer, a copy that already exists, a result that does not load, a file that changed during the question, and a linked file (Unix only). They use a made-up step from version 1 to 2, because no real step exists yet.
- Samples: `crates/cli/tests/settings_samples.rs` loads each file in `crates/cli/tests/settings/`. The first is the first-run file of 0.2.1.
- The app: `crates/tui/src/runtime.rs` and `crates/tui/src/render/tests/status_tests.rs` cover the warning in the status bar.

## History

- 2026-12-29: recorded. Supersedes the settings loading part of ADR-0021.
- 2026-12-29: built (issue #32), with these additions, approved by the user:
  - `version` and `default_profile` are in a `[settings]` table, so their place in the file does not depend on the order of its lines. A `default_profile` at the top of the file, where 0.2.x reads it, still works with a warning.
  - The file holds only the main version. The minor version is kept in the code (`CONFIG_VERSION`, now 1.0), and a change that is not breaking raises it without touching the file.
  - Warnings and migrations are sent as `tracing` events. No application log saves them yet: that needs its own decision and issue.
  - A migration keeps the old file as `config.toml.v1.bak`, or `config.toml.v1.2.bak` when that name is taken, and then puts the new file at `config.toml`. Under any other name, no start and no `--config` path would find it.
