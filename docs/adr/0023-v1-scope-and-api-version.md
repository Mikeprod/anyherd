# ADR-0023: V1 scope, and the v2 API

- Status: Accepted
- Date: 2026-12-18 (the v1 API deferred, user); V1 scope as written in the design's old milestones section, now in `docs/ROADMAP.md`
- Deciders: user
- Design sections: 1, 9
- Milestones: [V1](../ROADMAP.md#milestones)
- Supersedes: none

## Context

V1 needs a clear end. Also, Anytype offers a stable v1 API and a more convenient v2 API.
The project's key and all live work use v2.

## Decision

- **V1 is the release that delivers section 1 of the design as written**: browse, filter,
  select, bulk-edit, and move objects between spaces, with review, verify, the move log, and
  the source deleted only after a passing verify. V1 ends with M7.
- **The v2 API stays the default.** v2 is the more convenient API, and the project's key is
  v2-only. The v2 key gets 403 on v1 routes (2026-12-12).
- **v1 support is after v1 and not started.** If a user asks for it later:
  - `anyterm auth --v1` and the pairing routes (API-NOTES, "v1 fallback reference", spike
    2026-12-18);
  - a profile key `api = "v1" | "v2"` that the CLI and the TUI read;
  - a v1 read and write layer, since the v2 query options (`include`, `ids=full`,
    `format=md`) have no v1 form in the spec.
  - Templates, block copy and icons would be refused on a v1 profile.
  - A live v1 check comes first. A field-level check of each v1 endpoint against the v1
    reference is docs-only.
- Anything planned in the [GitHub milestones](https://github.com/Mikeprod/anyherd/milestones) after V1 is a
  later release. It does not block V1.

## Consequences

- A v1 profile is not a configuration switch. It is a feature with its own spike.
- V1 can ship with the v2 API alone.

## Alternatives considered

- Supporting v1 now. Rejected by the user on 2026-12-18.

## Verification

- The V1 open items and the ROADMAP status of each milestone (`docs/ROADMAP.md`). The V1 manual check list was removed on 2026-12-20; its open items moved to the roadmap.
