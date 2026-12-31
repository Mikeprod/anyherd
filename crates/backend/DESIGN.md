# anyherd-backend: design

Part of the [design](../../docs/DESIGN.md). The section numbers are the ones used there.
The Backend trait and the HTTP calls are described here; the rules for them are in
section 8 of the global design (`docs/DESIGN.md`, the safety rules) and in the API files.

## 2. Architecture: the backend

**Backend.** The `Backend` trait is in `crates/backend/src/lib.rs`, which is the source
of truth for its methods. The methods are grouped as follows. The list is a summary; the trait has more methods.

- Reads: spaces, what the key may do in each space, the own role in a shared space, object lists (with paging), the Bin of a space, types, properties, one
  object's values, one object as the planner needs it, whether an object is archived, and
  Markdown reads.
- Writes: creating and archiving objects, setting property values, writing blocks, placing
  body links, creating and archiving types and properties, creating templates, copying
  files, and creating collections and queries.

Methods return futures without `async-trait`. The HTTP implementation is `HttpBackend`.
Every request sends the `Anytype-Version` header with the configured `api_version` (default
`2025-11-08`, `docs/DESIGN.md` section 9). The header is built. It is kept as required on the
routes tested live (decision in `docs/API-NOTES.md`, 2026-12-06; ADR-0002). The desktop app listens on `127.0.0.1:31009`, the headless server on
`127.0.0.1:31012`. A gRPC backend is not built (ADR-0002).
