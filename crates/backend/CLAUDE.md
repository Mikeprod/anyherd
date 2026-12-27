# anyherd-backend

The only crate that talks to the Anytype HTTP API. Design: [DESIGN.md](DESIGN.md) (section 2). Modules: [MODULES.md](MODULES.md).

## Rules

- Root hard rules 5 and 6 apply in full. Every route used must be in `docs/API-REFERENCE.md`, with its live evidence in `docs/API-NOTES.md`. If it is not there, add a spike task instead of guessing.
- Run `api-notes-verifier` when a DTO or a route changes.
- Every request sends the `Anytype-Version` header (ADR-0002).
- `ApiKey` is redacted in `Debug`. Never log its value (ADR-0020).
- The HTTP client is `reqwest`, on the approved list (ADR-0003). Do not add another.
- Depends on `core` only.
- Live tests in `crates/backend/tests/` need `ANYHERD_TEST_SPACE` and a running Anytype. They do not run by default; run them only when the user asks.
