# ADR-0002: The HTTP API is the only backend; the Backend trait

- Status: Accepted
- Date: not recorded for the M1 choices; the Anytype-Version header was confirmed live on 2026-12-06
- Deciders: user; the header requirement was confirmed live on 2026-12-06
- Design sections: 2
- Supersedes: none

## Context

anyterm needs to read and write Anytype objects. The local Anytype API is the
supported route. The move needs IDs that the API may or may not preserve (ADR-0011).
The move also needs a backup that does not depend on another tool.

## Decision

- All Anytype access goes through the `Backend` trait in `crates/backend/src/lib.rs`.
  The UI and the move code depend on the trait, not on `HttpBackend`.
- The trait returns `impl Future<Output = ...> + Send` on its methods. It does not
  use `async-trait`.
- `HttpBackend` talks to the local API: the desktop app at `127.0.0.1:31009`, the
  headless server at `127.0.0.1:31012`.
- Every request sends the header `Anytype-Version: 2025-11-08`. It is mandatory on
  the routes tested live: whoami, spaces, types, properties, the object list and
  read, search, create, `PATCH`, archive, and the links read. Files, templates,
  collections and queries returned the same results with and without it.
- The backup before a move is built into anyterm (`anyterm_move::backup`, ADR-0017).
  There is no `anybackup` dependency and no shell-out.
- The trait's read and write methods are listed in `crates/backend/src/lib.rs`, which
  is the source of truth. The design does not repeat the list.
- A gRPC backend is not built. If the API cannot keep the IDs the move needs, a
  `GrpcBackend` would sit behind the same trait, off by default, behind a feature
  flag. The IDs are no longer a reason for it (ADR-0011).
- Backend errors reach the UI as `String`. They name no object, so they stay text (ADR-0031).

## Consequences

- A new API route needs a row in `docs/API-REFERENCE.md` before code uses it (CLAUDE.md
  rule 6). Each route has a live or fixture record in `docs/API-NOTES.md`.
- Tests use the local test server in `crates/backend/src/test_server.rs`, not a
  mock framework. Live tests are `#[ignore]` and run only on request (ADR-0022).

## Alternatives considered

- The `anytype` crate (stevelr/anytype, version 0.5.0, Apache-2.0). Rejected for now.
  Re-examined on 2026-12-21 (see History). Reasons, in order of weight:
  - **API version.** The crate calls the `/v1/...` routes. `HttpBackend` calls `/v2/...`,
    and v2 is the primary surface (ADR-0023, `docs/API-NOTES.md`). Using the crate would
    mean the upstream adds v2, or anyterm drops v2.
  - **Footprint.** A resolved build pulls in 387 unique crates, against 131 for
    `anyterm-backend`. The count includes `anytype-rpc` (gRPC), which is a non-optional
    dependency, a keyring store and an embedded database. This goes against the
    small-dependency goal in ADR-0003, and this design builds no gRPC backend.
  - **Coverage not confirmed.** The crate covers spaces, objects, types, properties,
    templates, views, search and files. It has `delete_archived` and `list_archived`, and
    an `include_backlinks` option, but no object-level restore that matches
    `restore_object`. Body links and referrers were not mapped to its calls.
  - **Maturity.** Pre-1.0, with no stability statement in its README.
  - **Scope of the saving.** Delegating maintenance would cover the transport and DTO
    layer only. The planner, move executor, verify gate, backups and dry-run logic stay
    in anyterm (ADR-0017, ADR-0018, ADR-0019), so most of the design still needs
    maintaining here.
  - The design's earlier wording allowed the crate only if its API covered what
    `HttpBackend` needs. It does not cover v2 and restore, so the direct calls stay.
- Delegating the backend to an outside maintainer, as a condition for changing the
  decision. Not adopted. Revisit only if the crate ships v2 support and a 1.0 release.
  If that happens, a spike would map the `Backend` trait onto the crate behind the
  same trait. The move code would not change. The spike needs a user decision under
  ADR-0003 before any `Cargo.toml` change.
- `async-trait` and `wiremock`. Not added: the design's section 2 snippet listed
  them, but the M1 decision replaced them, and the code does not use them.

## Verification

- Request-building and parsing tests in `crates/backend/src/http/tests/`, with the
  local test server.
- Live reads and writes: `crates/backend/tests/live*.rs` (ignored).
- The crate comparison above was done from its published source and the scratch
  build, not from a live run. Nothing in the code changed.

## History

- 2026-12-21: The `anytype` crate was re-examined against the Backend trait. The
  decision stays as written. The reasons are recorded under Alternatives considered.
  Re-check when the crate has v2 support and a 1.0 release.
