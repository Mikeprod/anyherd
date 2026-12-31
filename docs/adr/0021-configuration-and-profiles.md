# ADR-0021: Configuration and profiles

- Status: Accepted
- Date: not recorded for key resolution and pairing (M1); 2026-12-17 (profiles, ANYTERM_API_KEY scope); 2026-12-19 (config values in the file, inheritance)
- Deciders: user
- Design sections: 5, 8, 9
- Supersedes: none

## Context

An Anytype instance issues its own key, so a test instance and a production instance need
separate key files. A shell variable must not point a run at the wrong instance.

## Decision

- **File.** `$XDG_CONFIG_HOME/anyterm/config.toml`. The shape is in `docs/DESIGN.md`, section 9.
- **Key resolution (M1).** The key is read in this order: `ANYTERM_API_KEY`, then the
  profile's `key_file` (default `$XDG_CONFIG_HOME/anyterm/key`), then first-run pairing.
  Pairing runs only when stdin is a terminal. It creates a challenge, asks for the 4-digit code
  shown in the desktop app, exchanges it for a key, and saves the key with owner-only
  permissions on Unix. `anyterm auth` forces pairing again and replaces the saved key. The key
  is never printed.
- **Profiles (2026-12-17).** The config holds named profiles. `default_profile` names the one
  used without `--profile`. `[backend]` is the profile named `default`. A profile name uses
  letters, digits, `-` and `_`, and `default` is reserved.
- `--profile <name>` is a global flag. `anyterm --profile <name> auth` saves into that
  profile's key file.
- `ANYTERM_API_KEY` applies only to the default profile.
- In the TUI, `p` opens the picker. The TUI opens every profile that has a saved key at start,
  and does not pair the others. A profile without a key is listed as `(no key)` and cannot be
  switched to.
- A switch to a `prod` profile needs its name typed first. A switch is refused while a load or
  a write runs, so no result of one profile reaches the screen of another. The switch resets
  the screen: selection, plan, copy and preview all go.
- The status bar always shows the active profile's name.
- **Config values are in the file (2026-12-19).** Superseded by ADR-0050 for how missing
  values load; inheritance and `key_file` still hold. The code has no defaults for `kind`, `url`,
  `api_version` or `prod`. The first run writes the file with every value set. A missing value
  stops anyterm with an error that names the table and the key. A profile takes `url`, `kind`,
  `api_version` and `prod` from `[backend]` unless it sets them. `key_file` is never inherited.
- The unset `key_file` path (`key`, or `key_<name>`) is a naming rule, not a value, and stays in the code.

## Consequences

- Moving a profile to another URL is a config edit, not a code change.
- A missing key in the file is a clear error, not a silent default.

## Alternatives considered

- Code defaults for the URL and key file. Rejected on 2026-12-19: a default that is wrong for
  the user's instance is a data-safety risk.
- One global key with `--profile` only. Rejected: the environment variable would still apply
  to every profile.

## Verification

- `bin/anyterm/src/config.rs` tests (missing values, inheritance), `bin/anyterm/src/profiles.rs` tests.
- The TUI picker: `crates/tui/src/profile_flow/`.

## History

- 2026-12-29: the settings loading part is superseded by ADR-0050. The profiles, the file
  location and the rest of this record still hold.
- 2026-12-29: `default_profile` moves to the `[settings]` table (ADR-0050). At the top of the file
  it still works, with a warning.
