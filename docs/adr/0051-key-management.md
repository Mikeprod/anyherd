# ADR-0051: Key management: what is stored per profile, and how it is kept current

- Status: Proposed
- Date: 2027-01-02
- Deciders: user
- Design sections: 5, 9
- Supersedes: none

## Context

A profile's key is read from its key file (ADR-0021). What Anytype grants that key is not in the file. On `main`, Anyherd reads the grant only at pairing, prints it, and keeps nothing, so the profile list and the TUI show no permission for a profile.

The user wants the stored permission to be the profile's own record, in `config.toml`, refreshed from Anytype at every start so that it is current. Writing the file on every start is not wanted, so a write happens only when the value changes.

The config already has a comment-preserving writer for profile edits (`crates/cli/src/profile_edit.rs`, built on `toml_edit`). `anyherd profile default` and `prod` use it.

The user also wants the profile to record the key's expiry date, so that Anyherd can prompt for a new pairing before the key stops working. `GET /v2/auth/whoami` reports it as `key.expires_at`: an RFC 3339 time in UTC, or `null` for a key that never expires (`docs/API-NOTES.md`, "Key expiry, live (2027-01-02)", app 0.58.0).

## Decision

- **Where it is stored.** Each profile's table in `config.toml` holds one `permission` value: `read` or `write`. `write` stands for the API's `readwrite`. An answer that gives no permission, or an unknown word, is stored as `read`. The key file holds the key and nothing else.
- **Unknown never permits writing.** A permission that is not known counts as `read`. That covers a `whoami` answer with no usable `permission` for the key. Age of the key does not matter: every start asks Anytype, so a key paired long ago is not read-only for that reason.
- **A request fails at start.** The stored value is shown, marked as not checked. It does not permit writing. A failed request writes nothing to the config.
- **Writing needs a check.** Anyherd writes only when the check of this start says `write`, and so the config says it too. In every other case the key counts as `read`, until a later check succeeds. A key from `ANYHERD_API_KEY` has no stored value, so the check alone decides.
- **Anytype is not running.** The existing check decides it (`BackendError::is_unreachable`, no connection or a timeout). When it says so, Anyherd asks for no profile's permission at that address, and they show their stored values, marked as not checked.
- **The request fails while Anytype is running.** Anyherd retries it 2 times, because the fault may be in this one endpoint, then falls back on the stored value, marked as not checked. Each failed attempt is written to the log file. A `401` is an answer about the key, so it is not retried.
- **Where it is shown.** The key's permission is shown in the profile list only (`anyherd profile list` and the TUI's profiles), because it belongs to the profile. The Spaces pane shows no permission badge. The permission of each space still refuses writes (ADR-0052), because the API gives each space its own `permission` (`WhoamiGrantSpace`). Anytype gives a key one permission for all its selected spaces, `read` or `readwrite`, with no mix (user report, 2027-01-02). The per-space value is still the one checked.
- **The user's role is shown on each space.** The Spaces pane shows `[O]` owner, `[A]` admin, `[E]` editor or `[V]` viewer, and `[?]` when the role cannot be read or is another word. A space that is not shared shows its role too, which is `owner`. The badge replaces the `role:` line under the name.
- **The role is not stored.** It is a fact about one space, it can change at any time, and it is read again whenever it decides something (ADR-0052).
- **Old files.** Any permission file left next to a key by an unmerged build is ignored, with no migration. Nothing in `main` writes one.
- **When it is refreshed.** Every start asks Anytype for the key's permission, for each profile that has a key. The rule that calls it is in ADR-0052.
- **When it is written.** The config file is written only when the value from Anytype differs from the stored one. An unchanged value is not written. The edit goes through the comment-preserving writer in `profile_edit.rs`, and the result is parsed with the app's own rules before it is saved, as the other profile edits are.
- **Expiry.** Each profile's table also holds `expires_at`, a Unix timestamp (whole seconds, a TOML integer) made from `key.expires_at`. A timestamp names one instant whatever the time zone, including after a hand edit of the file. It is read from the same request as the permission and written under the same rule. A `null` answer means the key never expires: nothing is stored, and a stored date is removed.
- **Lifetimes.** Anytype offers 7, 30 or 90 days, a year, or no expiry when the user approves a pairing (reported by the user, 2027-01-02). Only a 7-day key and keys with no expiry have been read live.
- **Key name.** Pairing sends the profile's name in `app_name`, as `anyherd (<profile>)`, so that each key can be told apart in Anytype. Today every key is named `anyherd` (`APP_NAME` in `crates/cli/src/setup/key_file.rs`). Keys already paired keep their name until they are paired again.
- **Before the expiry date**, Anyherd warns, starting when a quarter of the key's lifetime is left (`expires_at` minus `created_at`), and at most 7 days ahead. A key with no expiry date never warns. It does not refuse to start the profile on the stored date alone.
- **At expiry**, Anytype decides. When a request returns `401`, Anyherd asks the user to pair again. A `401` also means an unknown or revoked key, so the message names expiry as the cause only when the stored date has passed.

## Consequences

- The stored value is the profile's own fact. Copying or restoring a key file no longer changes what is shown, because the answer is checked against Anytype at each start.
- A start now makes one read request for each profile that has a key. The cost is stated in ADR-0052.
- A key that can only read a space shows no mark on that space. The refusal notice says why.
- `config.toml` gets two new optional keys in the profile table, `permission` and `expires_at`. ADR-0050 says a change that does not break an existing file keeps the version, so this is not a version change. The config loader must accept the keys without error, and a check is needed that the app does not reject it: the config parser's handling of unknown keys was not checked when this record was written.
- A permission file left next to a key by an unmerged build is not read. It can be deleted by hand.
- The API's RFC 3339 time is parsed with `jiff`. The user approved adding it (2027-01-02), as part of implementing this record; ADR-0003 is updated in the same change.
- Anyherd has no log file for these attempts yet. The user plans to create it; logging the retries depends on it. Hard rule 5 applies: the key is never logged.
- A name with spaces and parentheses in `app_name` has not been tried live. It needs one pairing to check how Anytype shows it.
- Writes to `config.toml` from two running Anyherd instances at the same time could race. The current profile writes do not guard against this; the new refresh makes it more likely, so it needs the same check as the existing writes.

## Open questions

- None.

## Alternatives considered

- **A separate cache file in the data directory**, keyed by profile. Rejected for now: a second file the user can lose, and the config is already the place for per-profile data.
- **The OS credential store.** Rejected: the value is not secret, and it needs a dependency that ADR-0003 does not approve.
- **No storage, ask on every run.** Kept as the fallback for a profile whose config value cannot be written, for example a read-only config file.

## Verification

- The role words `owner`, `admin`, `editor` and `viewer` were seen live (`docs/API-NOTES.md`, "Member role spike, live", app 0.58.0).
- Not yet. Needed: tests for the write-only-on-change rule in `profile_edit.rs`, a test that a config with the new keys still loads, and tests for the expiry warning and for a `null` answer removing a stored date.
- Live check: not run. Needed: a profile whose stored value is changed by hand, then a start, to see it corrected and written once. Record the Anytype app version.

## History

- 2027-01-02: the permission badge leaves the Spaces pane and the role badge takes its place, decided by the user after the member role spike.
