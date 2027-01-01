# API reference (what the backend uses)

This file lists the Anytype API routes `crates/backend` calls, and only the points where the backend differs from the source of truth. It does not repeat the spec.

- Spec: `https://developers.anytype.io/openapi-v2.yaml`, `info.version` **2025-11-08**. Read the spec for schemas, fields and status codes.
- v1 reference (not used): `https://developers.anytype.io/docs/reference/2025-11-08/`.
- Live evidence, dated runs and open questions: [API-NOTES.md](API-NOTES.md).

## Versions that decide behaviour

- **API version:** `2025-11-08`. Sent in the `Anytype-Version` header (see below).
- **Anytype app version:** the behaviour below was checked on the desktop app, but the version of each check is not recorded in this file. The API does not report it: `GET /v2/auth/whoami` returns `api.version`, which is the API version (`2025-11-08`). The user reports the desktop app as 0.58.0, build 2026-12-16 UTC, with the library set to v0.51.16 (see [API-NOTES.md](API-NOTES.md#anytype-app-version)). On that app, the write burst sent no 429 in the user's run of 2026-12-23. Anytype 0.58.0 changed the API rate limit (user report: the limit is no longer hit). Until a live run on 0.58.0 or later confirms it, treat the pacing rule in this file as measured on an earlier app. See [API-NOTES.md](API-NOTES.md#rate-limit-live-2026-12-19).

## Base URL, auth, headers

- Base URL: `http://127.0.0.1:31009` (spec `servers`). The headless port is not verified; see API-NOTES.
- Auth: `Authorization: Bearer <api_key>`. The key is never sent in a query or body.
- `Anytype-Version: 2025-11-08` is sent on **every** request. The spec declares it only on `POST /v2/auth/challenges` and `POST /v2/auth/api_keys`. The backend keeps the header everywhere because of the design decision in [DESIGN.md](DESIGN.md) section 2 and [ADR-0002](adr/0002-http-backend-and-backend-trait.md). Live tests showed the same result with and without it on the routes checked ([API-NOTES.md](API-NOTES.md#design-points-to-confirm-with-the-user)).

## Routes used

"Spec" means the path and method are in the spec. "Live only" means the route is not in the spec, so it is confirmed only against the running app.

| Method and path | Used for | Module | Status |
|---|---|---|---|
| `POST /v2/auth/challenges` | Pairing: request a 4-digit code | `pairing.rs` | Spec |
| `POST /v2/auth/api_keys` | Pairing: exchange the code for a key | `pairing.rs` | Spec |
| `GET /v2/auth/whoami` | What the key may do, as a whole and in each space (`spaces=true`) | `http/access.rs` | Spec |
| `GET /v2/spaces/{s}/members` | Count the members, to see if a space is shared | `http/access.rs` | Spec |
| `GET /v2/spaces/{s}/members/me` | The user's own role in a shared space | `http/access.rs` | Spec |
| `GET /v2/spaces` | List spaces | `http/catalog.rs` | Spec |
| `GET /v2/spaces/{s}/objects` | List objects | `http/catalog.rs` | Spec |
| `POST /v2/spaces/{s}/search` | Search, type filter, Bin list (`is_archived=true`), backlinks by filter | `http.rs`, `http/catalog.rs` | Spec |
| `GET /v2/spaces/{s}/templates` | List templates, optional `type=` filter | `http.rs`, `http/catalog.rs`, `http/reads.rs` | Spec |
| `GET /v2/spaces/{s}/types` | List types | `http/catalog.rs` | Spec |
| `GET /v2/spaces/{s}/types/{key}` | Read a type document | `http/reads.rs` | Spec |
| `PATCH /v2/spaces/{s}/types/{key}` | Set `default_template`, add a property | `http/writes.rs` | Spec |
| `POST /v2/spaces/{s}/types` | Create a type | `http/writes.rs` | Spec |
| `GET /v2/spaces/{s}/properties` | List properties | `http/catalog.rs` | Spec |
| `POST /v2/spaces/{s}/properties` | Create a property | `http/writes.rs` | Spec |
| `POST /v2/spaces/{s}/objects` | Create an object (shortcut form, or document form for icons) | `http/writes.rs` | Spec |
| `GET /v2/spaces/{s}/objects/{id}` | Read an object: `include=properties`, `include=blocks`, `include=properties,blocks`, `ids=full`, `format=md` | `http/reads.rs`, `http/writes.rs` | Spec |
| `PATCH /v2/spaces/{s}/objects/{id}` | Edit: `set_properties`, `insert_blocks` | `http/writes.rs` | Spec |
| `DELETE /v2/spaces/{s}/objects/{id}` | Archive (default), or `?permanent=true` | `http/writes.rs` | Spec (archive). `permanent` is live only |
| `POST /v2/spaces/{s}/objects/{id}/restore` | Restore from the Bin | `http/writes.rs` | Live only |
| `POST /v2/spaces/{s}/templates` | Create a template (document form) | `http/writes.rs` | Spec |
| `GET /v2/spaces/{s}/collections/{id}/objects` | Collection members | `http/collections.rs` | Spec |
| `POST /v2/spaces/{s}/collections` | Create a collection with item ids | `http/collections.rs` | Spec |
| `POST /v2/spaces/{s}/queries` | Create a query (set) from type and filters | `http/collections.rs` | Spec |
| `GET /v2/spaces/{s}/queries/{id}/views` | Read a query's stored filter | `http/collections.rs` | Spec |
| `POST /v2/spaces/{s}/files` | Upload a file (multipart `file`) | `http/files.rs` | Spec |
| `GET /v2/spaces/{s}/files/{id}/content` | Download file bytes | `http/files.rs` | Spec |

Paths not listed here are not called by the backend. Their status is in the spec.

## Where the backend differs from the spec

- **Paging on search.** `limit` and `offset` go in the **query string** of `POST .../search`. Sent in the body, `offset` is refused with 400. The spec lists them as parameters without saying where for search. Confirmed live: [API-NOTES.md](API-NOTES.md#copy-ids-live-spike-2026-12-06).
- **Markdown read.** `GET .../objects/{id}?format=md` returns a JSON envelope `{etag, id, type, markdown}`, not plain text. The backend reads `markdown`. Confirmed live: [API-NOTES.md](API-NOTES.md#markdown-read-live-scratch-term-2026-12-06).
- **Type on rows.** `ObjectRow.type` holds the **type key** (for example `task`), not an id. Confirmed live: [API-NOTES.md](API-NOTES.md#types-and-defined-properties-live).
- **Bin.** The Bin is the space's archived objects, listed with `POST .../search` and `filter: "is_archived=true"`. Restore and `permanent=true` are not in the spec. Confirmed live: [API-NOTES.md](API-NOTES.md#bin-archived-objects-live).
- **Permanent delete of an app-made object** returns 403 `not_created_by_this_key`. The backend maps it. Confirmed live: [API-NOTES.md](API-NOTES.md#permanent-delete-of-an-app-created-object-live-2026-12-20).
- **Rate limit.** The backend paces writes: a burst of 60, then 1 per second. Reads and searches are not paced. A 429 is retried up to 6 sends. Measured before the change noted above: [API-NOTES.md](API-NOTES.md#rate-limit-live-2026-12-19). The pacer lives in `http/pacing.rs`.

## Out of scope

- v1 routes (`/v1/...`): not used. History in [API-NOTES.md](API-NOTES.md#v1-fallback-reference-history). See [ADR-0023](adr/0023-v1-scope-and-api-version.md).
- Chat, widgets, discussion: not used. Of the member routes, only the two above are used.
- Global `POST /v2/search`: not used. The backend searches per space.
