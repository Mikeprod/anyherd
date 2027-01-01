# Module map: backend

Part of the [module map](../../docs/MODULES.md). Rules for this crate are in [CLAUDE.md](CLAUDE.md).

## Backend (`crates/backend`)

The only crate that talks to the Anytype HTTP API.

| Module | Purpose |
|---|---|
| `lib.rs` | The `Backend` trait the rest of the code uses, and `QueryDefinition`. |
| `auth.rs` | The `ApiKey` type. Redacted in `Debug`; never log the value. |
| `error.rs` | `BackendError` and `Result`. |
| `dto.rs` | Wire types for the read endpoints. Unknown fields are ignored. |
| `dto/tests.rs`, `dto/type_definition_tests.rs`, `dto/warning_tests.rs` | Tests for the wire types. The type test reads a saved fixture. |
| `http.rs` | `HttpBackend` struct and shared helpers. |
| `http/backend.rs` | The `Backend` trait implementation. Each method forwards to a module below. |
| `http/transport.rs` | Request building, sending, and response handling. |
| `http/reads.rs` | Read calls: spaces, objects, types, properties. |
| `http/writes.rs` | Write calls: create, set properties, archive. |
| `http/access.rs` | What the key may do in each space (`whoami`), and the own role in a shared space. |
| `http/catalog.rs` | Calls for types, properties, templates. |
| `http/collections.rs` | Collection and query calls. |
| `http/files.rs` | File download and upload. |
| `http/pacing.rs` | Keeps one client under the local API request limit: a burst, then a steady rate; retry waits. |
| `links.rs` | Outgoing links of one object, for the planner. |
| `schema_steps.rs` | Applies the type and property creations from step 0. |
| `query.rs` | The `QueryDefinition` type, used to create queries. |
| `pairing.rs` | First-run pairing with the Anytype app. |
| `test_server.rs` | A tiny HTTP server for tests. It checks the exact requests made. |
| `tests.rs` | Backend-level tests. |
| `crates/backend/tests/common/mod.rs` | Helper shared by the live tests: `skip_unless_set`, which skips a test whose variables are unset. |
| `crates/backend/tests/live*.rs` | Live, ignored tests. Need a running Anytype and `ANYHERD_TEST_SPACE`. |
| `crates/backend/examples/write_burst.rs` | Write-burst benchmark for the local API's write limit. A manual tool, not a test: `cargo run -p anyherd-backend --example write_burst`. |
| `http/tests/` | Tests for the HTTP calls, one file per kind of call. |
| `*/tests.rs` | Test roots: one per module that has tests. |

Tests under `http/tests/` are grouped by the kind of call they check. The live tests under `crates/backend/tests/` do not run by default.
