# ADR-0052: Anyherd asks for each key's permission and the user's role, and refuses writes they do not allow

- Status: Proposed
- Date: 2027-01-02
- Deciders: user
- Design sections: 5, 9
- Supersedes: none

## Context

The TUI's profile picker and `anyherd profile list` are meant to show what each key may do. On `main` they show nothing: Anyherd reads the grant only at pairing and keeps it nowhere, so a profile has no permission to show.

The user asked for the answer to come from the source, shared by the command line and the TUI, and for it to be refreshed at each start so that the profile's permission is sure. The storage is decided in ADR-0051.

The request is `GET /v2/auth/whoami`, which `crates/backend` already uses for the key's permission (`docs/API-NOTES.md`, "Key permissions and members").

A permission does not say what the user may do. A viewer's key and space both report `readwrite`, and a dry run of a create or an edit returns 200. The write then fails with 500, and a refused edit reads back for a while. A viewer can even create a property (201). Only `GET /v2/spaces/{s}/members/me` tells the roles apart (`docs/API-NOTES.md`, "Member roles with a readwrite key" and "Member role spike, live", app 0.58.0).

## Decision

### Who may write

- **Both must allow it.** A space is writable only when Anytype confirms the key's permission there as `readwrite` **and** the user's role there as `owner`, `admin` or `editor`.
- **Everything else refuses:** `viewer`, any other role word, a role that cannot be read, `read`, and an unknown permission. This holds even when the key says `readwrite`.
- **What refuses means.** Every write shows a notice and sends nothing to Anytype: edit, bulk change, new property or type, Bin restore and delete, and a move from or into the space. Browsing still works, and a reload reads the role again.
- **A copy needs only a writable target.** A copy keeps the originals and writes nothing to the source, so a space where the user is a `viewer` may be copied from. A viewer can read everything a copy needs; a whole copy from a viewer's space has not been run. A key's permission is the same in all its spaces (user report, ADR-0051), so a `read` key can copy nothing, because it cannot write to any target. The command line has no copy yet, so `anyherd move` needs both spaces writable.
- **A personal space** is treated like any other: `members/me` answers `owner`.

### When it is asked

- **Roles** are read with `members/me` for every space, at start, on reload and on a profile switch. The member count is no longer read.
- **Again before every write,** the key's permission and the role of each space the write touches are read again. This includes the resume of an interrupted move. `anyherd move` also reads them before its plan.

### The key's permission

- **At each start** (the TUI's start, and each `anyherd profile list`), for each profile that has a key, Anyherd asks Anytype for the key's permission with `probe_key_access` (`crates/backend/src/probe.rs`). The answer is compared with the stored value, which is written only when it differs. The stored value is kept in the profile's config table, as ADR-0051 decides.
- **The rule lives in one place**, `profiles::permission_of` in `crates/cli/src/profiles.rs`. `open_all` (the TUI and the command line) and `rows` (`anyherd profile list`) both call it.
- **An unknown answer** (the API gives no permission) counts as `read` (ADR-0051). A failed request does not stop the command or the TUI. While Anytype is running it is retried 2 times, each failure is logged, and then the stored value is shown, marked as not checked; it does not permit writing. When Anytype is not running, no profile at that address is asked (ADR-0051).
- **A key from `ANYHERD_API_KEY`** for the default profile is asked for like any other, and its answer is never stored, because it is not the key that was paired. Without the question it would be unknown, and so could not write.
- **The active profile** is asked by `open_all` at start. The TUI's own `load_access` also asks, so the active profile is asked twice at start. Both are read-only; merging them is possible and not decided here.

## Consequences

- A start reads one `members/me` for each space, and a write reads the grant and the role of each space it touches once more.
- A role changed by the owner arrives almost at once (seen within seconds), so the check before a write catches a change made since the last load.
- A change made **during** a move is not caught by the check. The write then fails with 500. A 500 is not retried, and the source is deleted only after every write and the verify succeed (`crates/move/src/exec.rs`), so the originals stay.
- A re-run of such a move skips the copies already made and reads them back, and a refused value can still read back. The check before the resume refuses it while the user is a viewer. In the one case seen, the value was gone once the user was editor again. Whether that always holds is not checked.
- Each start sends one read request per profile that has a key. On a profile list with many profiles, that is the cost. Rate limits are recorded in `docs/API-REFERENCE.md`, and the number of requests at start should be checked against them.
- `anyherd profile list` makes requests to Anytype, so it is no longer read-only from the files. `crates/cli/DESIGN.md` and `docs/user/cli.md` must say so when the change is made.
- The answer shown is the one Anytype gave at this start, or the stored value if the request fails.

## Alternatives considered

- **Ask only when nothing is stored.** Rejected by the user: the permission has to be confirmed at each start, and a stored value can go stale when a key's grant changes.
- **Ask from the TUI only.** Rejected: the command line would show a different answer for the same profile.
- **Cache the answer for a time.** Not chosen: it is a second source of staleness, and the user asked for a check at each start. It can be reconsidered if the request count is a problem.

## Verification

- Needed: tests that `viewer`, an unknown word and an unreadable role refuse each write; that a copy from a viewer's space is allowed; that a role change between the plan and the run refuses the run; and that a 500 on any move write leaves the source in place.
- Tests: the retries and the 401 case (`crates/backend/src/probe.rs`); a changed answer is saved, an answer without a permission is `read`, and no answer shows the saved value as not checked (`crates/cli/src/profiles.rs`); unknown refuses writes (`crates/cli`, `crates/tui`). No test covers the skip of other profiles when Anytype is not running.
- The retries are logged with `tracing`. Anyherd has no log file yet, so nothing keeps them.
- Live check: not run. Needed: a start with a profile whose stored value is changed by hand, to see it corrected, and a start with Anytype closed. Record the Anytype app version.

## History

- 2027-01-02: the user's role joins the rule, decided by the user after the member role spike.
