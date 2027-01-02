# API notes

Live evidence, spike results, open questions and history for the Anytype API. The routes the backend calls, and where it differs from the spec, are in [API-REFERENCE.md](API-REFERENCE.md). Code and docs cite these sections by name (`docs/API-NOTES.md, "<section>"`), so keep a section's name when you edit it.

A fact is **confirmed** when it was seen on a live instance (the section gives the date and the scratch space), and **open** when it has not been checked live.

## Spec checks

- **2026-12-12:** spec `info.version` 2025-11-08. Every `/v2` path the backend called was in the spec. Not in the spec: restore, and `permanent` on DELETE.
- **2026-12-24:** spec re-read at `https://developers.anytype.io/openapi-v2.yaml`. `info.version` still 2025-11-08. Every route in [API-REFERENCE.md](API-REFERENCE.md) is in the spec, except restore and `permanent` on DELETE. `Anytype-Version` is still declared only on the two pairing routes.
- The Anytype app version for each check is not recorded. Record it with the next live run.

## Anytype app version

- Anytype 0.58.0 changed the API rate limit (user report: the limit is no longer hit; the user believes this follows support for AI agents and connectors). The results in "Rate limit, live" were taken on an earlier app. A live re-run on 0.58.0 or later is open.
- **Versions reported by the user (2026-12-24):** the desktop app is 0.58.0, build 2026-12-16 UTC. The library version the user has set is v0.51.16. Both are typed in by hand, not read from the API.
- **Write-limit run on 0.58.0 (user report, 2026-12-23):** the write test in `live_rate_limit.rs` failed because no 429 appeared. The test now passes in that case and prints "no write limit observed on this app".
- **Re-run, 2026-12-24** (`live_rate_limit.rs`, both tests, scratch space, app 0.58.0, build 2026-12-16 UTC): 500 unpaced reads had no 429 (2573 ms). 150 unpaced creates had no 429, so no write limit was observed. All 150 objects were deleted permanently (0 failed). Both tests passed.
- **The API does not report the app version.** `GET /v2/auth/whoami` returns `api.version`, which is the API version: on 2026-12-24, on app 0.58.0 (build 2026-12-16 UTC), it returned `"2025-11-08"` (the spec gives the field no description). The app version has to be read in the app itself (Settings or About), and each live run should record it by hand.

## Key permissions and members, live (2026-12-31)

Read only, app 0.58.0 (`Anytype.exe` file version, app started 2026-12-31 13:49), on `127.0.0.1:31009`. The key was a scoped `readwrite` key limited to the two scratch spaces, and the member routes were read in those two spaces only. The spec was read the same day.

- **`GET /v2/auth/whoami`** returns 200 with `key`, `scope`, `grant`, `api` and `key_status` (`scoped`). `grant` has `scoped: true`, `restricted: true`, `all_spaces: false`, `permission: "readwrite"` and `spaces`, one `{id, name, permission}` for each granted space. Confirmed.
- **The ids match.** `grant.spaces[].id` has the same short form as the `id` of `GET /v2/spaces`, and both ids matched. With `ids=full` they are the full ids, which do not match. So the backend does not send `ids`.
- **`spaces=true`** changed nothing for this limited key. The spec says it lists the spaces of a key that covers every space. Not checked live.
- **`GET .../members/me`** returns 200 `{id, name, role, identity}`. **`GET .../members?limit=2`** returns 200 with `data` (the same row shape), `total`, `offset`, `limit` and `has_more`. In both spaces `total` was 1 and `role` was `owner`.
- **Values of `permission`:** the spec gives `read` and `readwrite` for the pairing answer (`ApiKeyGrant`). It gives no list for `whoami`. Only `readwrite` was seen.
- **No mix of permissions** (user report, 2027-01-02, app 0.58.0): so far Anytype gives a key either `read` or `readwrite` on all its selected spaces. Not checked live.
- **Open:** a key with `read`, a key for all spaces, a legacy key, and any role other than `owner`, `editor` and `viewer` (see "Member roles with a readwrite key"). The spec lists no values for `role`, so Anyherd shows the API's word as it is and refuses nothing because of a role.

## Member roles with a readwrite key, live (2027-01-02)

App 0.58.0 (`Anytype.exe` file version, app started 2026-12-31 13:49), on `127.0.0.1:31009`. The key was a scoped `readwrite` key of a second user, first a viewer and then an editor in the scratch space `anyherd-test-source`. Every write was made in that space.

**As a viewer**

- **The role is `viewer`.** `GET .../members/me` returns `role: "viewer"`. `GET .../members` returns `total: 2`, with the roles `owner` and `viewer`.
- **`whoami` does not show it.** `grant.permission` and the space's own `permission` are both `readwrite`. They say what the key was granted, not what the user may do. The role has to be read as well.
- **A dry run does not show it either.** With `dry_run=true`, creating an object, `set_properties` and creating a type all return 200. Only the archive dry run is refused.
- **Create** (`POST .../objects`): **500** `internal_error`, "... put tree: failed to rebuild from storage: insufficient permissions". No object is listed or found by search afterward.
- **Edit** (`PATCH .../objects/{id}`, `set_properties`): **500** `internal_error`, "apply edit state: insufficient permissions". **The refused value is still readable afterward.** `description` was set to `spike`, then to an empty string. Both calls returned 500, and the read back after the second had the empty string, with `last_modified_by` and `last_modified_date` changed. It was still there about a minute later. So a read after a refused edit does not prove that the edit was refused or saved. About 9 minutes later, after the role was changed to editor, the value was gone and the object had no `last_modified_date`. So the change was never saved. What cleared it is not known.
- **Archive** (`DELETE .../objects/{id}`): **403** `forbidden`, "refused by its restrictions: restricted: Delete", for the dry run and the real call. The object stays listed.

**As an editor**

- **The role is `editor`**, in `members/me` and in the member list. `whoami` still says `readwrite`, as it did for the viewer.
- **A role change applies to the same key.** The owner changed the role between two calls. The key was not paired again (same `key.created_at`) and the app process was not restarted. The next read gave the new role, and the writes were accepted.
- **Writes work.** On a new object, `spike-editor-20270102-102232`: create 201, `set_properties` 200 and the value read back, archive 200, restore 200. The object was then archived and is in the Bin of the space.

**Both**

- **Keys belong to one account.** In the same session, the key of the default profile, which worked on 2026-12-31, returned **401** "invalid api key" on the same address. The likely cause is that the app was signed in as the second user. Not confirmed.
- **Open:** other role words (an admin, or a member waiting for approval), how long a role change takes to arrive, and a file upload, a restore and a permanent delete as a viewer.


## Member role spike, live (2027-01-02)

App 0.58.0 (`Anytype.exe` file version, app started 2026-12-31 13:49), on `127.0.0.1:31009`. The key was the `tester` profile's scoped `readwrite` key, no expiry. Writes were made in `anyherd-test-source` only. The owner changed the role from a second device.

- **The Admin role is `admin`.** The app offers it. `members/me` and the member list return `admin`, `whoami` says `readwrite`, and create (201), `set_properties` (200) and archive (200) work. The probe, `spike_admin-20270102-1203*`, is archived in the Bin.
- **A viewer can create a property.** `POST .../properties` returned **201** for a viewer. The property was still listed as a viewer and after the role went back to editor. The user reports it in the app as a personal property of the viewer, not shared with the other members (screenshot 2027-01-02: a Text property with 0 objects). Why it is accepted and not shared is not known. So a viewer is not read only through the API.
- **Other writes are refused for a viewer.** File upload, restore, collection create and `set_properties` each returned **500** `internal_error`, "insufficient permissions".
- **A viewer can read** the object list, an object with blocks, its markdown, types, a type, properties, templates, collection items, the Bin, members and file content (all 200).
- **The refused value:** it read back on the object at once and after 1 minute, as a viewer. Search did not find it. It was gone at the first read after the role was editor again (about 3 minutes after the edit). Whether it goes by itself while the user stays a viewer is not checked.
- **A role change is almost immediate.** To viewer: seen at 11:54:11 by a 2-second poll of `members/me` (the user reports it as almost immediate). To editor: clicked at 11:58 (user report, to the minute), seen at 11:58:01.6 by a 1-second poll.
- **A space that is not shared:** in a private space (read only, approved by the user), `members/me` returned `owner` and `members` had `total: 1`. The grant's permission was `readwrite`.
- **Not checked:** a permanent delete as a viewer, an invited, waiting or removed member, and a `read` key.
- **Left in `anyherd-test-source`:** `spike_read`, `spike_delete`, `spike_binned` (in the Bin), `spike_file`, `spike_collection`, all ending `-20270102-115149` (the file `.txt`), and the property `spike_viewerprop_20270102_115149`.

## Key expiry, live (2027-01-02)

Read only, app 0.58.0 (`Anytype.exe` file version, app started 2026-12-31 13:49), on `127.0.0.1:31009`: `GET /v2/auth/whoami` with three scoped keys. No value of any key was printed.

- **`key`** holds `id`, `name`, `created_at` and `expires_at`. Confirmed.
- **A key with no expiry** returns `expires_at: null`. The user confirms that `null` means the key never expires. The spec types the field as a string and does not mention `null`.
- **A key with an expiry** returns an RFC 3339 time in UTC with whole seconds: `2027-01-09T00:15:19Z`, 7 days after its `created_at`, `2027-01-02T00:15:19Z`. One such key was seen.
- **Open:** what an expired key returns. The spec says `401`, the same answer as for an unknown or revoked key. Not checked live.

## Queries / sets

- A query stores a filter, not object IDs. Recreating it in another space only requires the type and property keys to exist there ("a key that type does not carry is refused").
- **Query spike, live** (2026-12-07, approved by the user, `<source-space-id>` only, deleted permanently after reading): `POST .../queries` with `{"name","type":"task","filters":[{"property":"done","condition":"equal","value":false}]}` returns 201 `{"id","type":"query","etag"}`. The stored filter is read back in two places. (1) `GET .../objects/{id}?include=properties,blocks`: the type is in `query_source.types` (`["task"]`), and the filter is in `blocks[]` with `type: "dataview"`, in `views[0].filters` in the same `{property, condition, value}` shape as the request. (2) `GET .../queries/{id}/views`: `data[0].filters` has the same filter, with `id` and `name` on the view. Members of an empty match read back as `total: 0`. `DELETE .../objects/{id}?permanent=true` returns 200 `{"permanent": true}`. Recreating a query in the target needs `type` from `query_source.types[0]` and `filters` from the view. Sorts and columns are not checked.

## Collections

- A collection create takes up to 1000 object IDs, and each must resolve in the space. Confirmed in "Copy probes, live" and "Cross-space, live".

## Files

- Upload: `POST .../files` (multipart, `file` field) returns 201 with the file's `id`, `name`, `mime_type` and `size`. Download via `GET .../files/{id}/content` returns the same bytes. Confirmed 2026-12-06 ("Copy probes, live").
- An upload of bytes the space already holds returns the existing id: see "File upload of bytes the space already holds".
- A file block must name a file in the same space: see "File block, live spike (2026-12-18)".
- File delete: no route found in the spec or the backend. Open.

## Confirmed on a live instance

Write probes run on the scratch space (`ANYHERD_TEST_SPACE`), 2026-12-05. Live responses, not fixtures:

- **W1 create**: `POST /v2/spaces/{space}/objects` with `{"type":"task","name":"spike-object-a","template":"none"}` returns 201 `{"id","type","etag"}`. The id is in the response.
- **W5 set properties**: `PATCH /v2/spaces/{space}/objects/{id}` with `{"ops":[{"op":"set_properties","set":{"done":true,"description":"spike-text"}}]}` returns 200 `{"etag","diff_stats","warnings"}`. A checkbox value is a boolean. A property not on the type (`description` on `task`) is still stored, with a warning. `GET .../objects/{id}?include=properties` returns `{"id","type","properties":{...}}` with plain values (`done: true`, `description: "..."`), plus system fields (`created_date`, `creator`, `last_modified_date`, `origin`, `resolved_layout`).
- **W3 archive**: `DELETE .../objects/{id}` returns 200 and moves the object to the Bin, with a restore route (`POST .../objects/{id}/restore`) and `?permanent=true` for permanent delete. After archiving, `GET .../objects` and an unfiltered `POST .../search` no longer list it, but `GET .../objects/{id}` still returns 200.

## Types and defined properties, live

Checked on 2026-12-05 in `scratch term`:

- **Object rows carry the type key**: list and search rows have `"type":"task"`. The editor reads it as `ObjectSummary.type_key`.
- **Type properties**: `GET /v2/spaces/{space}/types/{key}` returns an AnyBlock document (`kind: object_type`). The properties a type defines are in `type_settings.property_definitions`, each with `property` (key), `format` and optional `section`. For `task` these are type, tag, backlinks, assignee, done, due_date, linked_projects, status, created_date, creator, links and three hidden date and user fields. They do not include `name`, `description`, `file_ext` or `size_in_bytes`. The `dataview` block's `properties` and `views[].columns` are not the type's list: they include properties the type does not define. The editor reads `property_definitions` and keeps the writable formats. Live: writing `description` on a `task` is stored, with a warning that it is not on the type.
- **Type id** (2026-12-31, app 0.58.0, started 2026-12-31T13:49:57 local time; read only, in the `anyherd-test-source` space): `GET .../types/{key}` for `task`, `note` and `template` returns a top-level `id`, a string of 59 characters that is not the key. The rows of `GET .../types` have no id in the spec. Confirmed.
- **Not checked**: the `views` in the document, and types with no `type_settings`.

## Bin (archived objects), live

Checked on 2026-12-05 in `scratch term`:

- **List the Bin**: `POST /v2/spaces/{space}/search` with body `{"filter":"is_archived=true"}` returns the archived objects, paged like other search results (`has_more`, `offset`, `limit`). Rows are `id`, `name`, `type`. Confirmed.
- **Filter syntax**: the compact filter takes `is_archived=true` (a property key, `=` exact match). `is_archived:true` is a 400 parse error, and `archived=true` is refused as an unknown property key. The 400 body lists the known keys and links to `GET /v2/schemas/filters` for the grammar.
- **Restore**: `POST .../objects/{id}/restore` with body `{}` returns 200 `{"id","type"}`. The object leaves the Bin (`is_archived=true` no longer lists it), comes back in an unfiltered search, and `is_archived` is absent from its properties. Confirmed.
- **Permanent delete**: `DELETE .../objects/{id}?permanent=true` on an archived object returns 200 `{"id","type","permanent":true}`. Afterward `GET .../objects/{id}` returns 410. The spec only documents archive on DELETE. `permanent` was not in it and is confirmed live here.
- **Not in the Bin**: the spike objects `spike-object-a`, `-b` and `-c` were not found in the Bin on this date. Only the probe objects of the M3 live test were.
- **One Bin per space** (2026-12-06, user and live probe): an archived object appears in the Bin of its own space (`is_archived=true` in `<source-space-id>`) and not in the other space's Bin (`<target-space-id>`).
- **Permanent delete without archiving** (2026-12-06): `DELETE .../objects/{id}?permanent=true` on an object that is not archived returns 200, the object returns 410, and it is not in the Bin. Archive plus permanent works the same way.
- **Archived state on read** (2026-12-07, live probe): `GET .../objects/{id}?include=properties` of an archived object has `"is_archived": true` in `properties`. The key is absent once restored or never archived. The move planner uses it to keep Bin objects out of a move.
- **Not checked**: archived types and properties, and whether `_bin` as a widget target lists anything (`GET .../widgets` returned empty in this space).
- **Types of the test space**: 14, including `task`, `note`, `project`, `page`, `image`, `file`. Properties include `done` (checkbox), `description` (text), `due_date` (date), `assignee` (objects).
- **System type keys for copies** (2026-12-07, read-only probe of `<source-space-id>`, `GET .../types`): the types list holds `template`, `collection`, `query` and `file` as type keys, next to `audio`, `bookmark`, `chat_derived`, `image`, `note`, `page`, `project`, `participant`, `task` and `video` (14 in all). Each is a type key, so the Types pane and the `type:` filter reach them (the pane shows every row of the list). Object kinds as the API reports them: a template reads as `"type":"template"` and its list row has `template_for` (type key); a collection create returns `"type":"collection"`; a query create returns `"type":"query"`; a file upload returns no `type` field. `GET .../collections`, `.../queries` and `.../files` return 404 in this space, so these objects are reached by search with a type filter, not a list route. A search by type key (`query` empty) returned no rows for `template`, `collection`, `query`, `file` or `image`, because the space holds none of them; the filter over these keys is not yet confirmed on live objects.
- Still open: how a property on a type is added (`add_property` op), and the select and object value shapes (P13).

- `POST /v2/spaces/{space_id}/search` with body `{ "query": "", "type": "<type key>" }` returns the objects of that type. Reported by the project owner after live use of the M2 type filter. Not yet recorded as a fixture.

## M3 property writes (live, scratch space)

Checked live on 2026-12-05 with `crates/backend/tests/live_write.rs` (`--ignored`), in `ANYHERD_TEST_SPACE` only. The test creates a `task` probe, writes, reads back, and archives it.

- **Property formats**: `GET .../properties` returns `format` values `checkbox`, `number`, `text`, `url`, `date`, `objects`, `select`, `multi_select`. The editor's writable set (`text`, `url`, `email`, `phone`, `number`, `checkbox`) matches these names. `email` and `phone` are not in this space, so they are unconfirmed.
- **Checkbox**: `set_properties` with a JSON boolean reads back as `true`. Confirmed.
- **Text**: a JSON string reads back as the same string. Confirmed.
- **Number**: a JSON number reads back as the same number. Confirmed.
- **Write**: `PATCH .../objects/{id}` with `{"ops":[{"op":"set_properties","set":{key: value}}]}` returns 200. Confirmed.
- **Warnings**: each warning is an object with `message`, `hint`, `path` and `see_also`. A property not on the object's type is still stored, with a warning. The TUI shows `message`. Confirmed.
- **Read**: `GET .../objects/{id}?include=properties` returns plain JSON values. System fields (`created_date`, `creator`, `name`, `origin`, `resolved_layout`, `last_modified_*`) come back too. Values other than text, number and checkbox are shown as JSON text and not written.
- **Probe cleanup**: each probe is archived with `DELETE`, which puts it in the Bin. The Bin can be listed and emptied as described above.


## Still open

These need a running Anytype and `ANYHERD_TEST_SPACE`. Do not run them on a real space (CLAUDE.md rule 1).

- The headless base URL port (`31012`, named in the MCP README). Unverified.
- The property JSON for `select`, `multi_select` and `date` values. Object-valued properties are confirmed as ID arrays ("Links, live").
- A file delete endpoint (see Files above).
- `GET .../objects/{id}?format=md` returns 500 for image and file objects. Suspected: binary content. Until it is known, the preview shows "No text preview" on any 5xx for this request (`Load::Unavailable`, TUI).
- Whether `ObjectRow` carries tags and a status property. Needed for the `tag` and `status` filter terms (DESIGN section 4). Until then the bar rejects them.
- The rate limit on Anytype 0.58.0 or later (see "Anytype app version").

## Links, live (scratch space, 2026-12-06)

Checked with `ANYHERD_TEST_SPACE` only. Two tasks were linked and read back.

- **Property link**: `PATCH .../objects/{id}` with `{"ops":[{"op":"set_properties","set":{"linked_projects":["<target id>"]}}]}` returns `properties_changed: 1`. The read shows `"linked_projects": ["<target id>"]`: an array of plain ID strings. Confirmed.
- **Body link**: `PATCH` with `{"ops":[{"op":"insert_blocks","blocks":[{"type":"link","object_id":"<target id>"}]}]}` returns `blocks_added: 1` and an id in `created_blocks`. The read with `include=blocks` shows `{"id":"...","type":"link","object_id":"<target id>"}`. Confirmed.
- **One read for both**: `GET .../objects/{id}?include=properties,blocks` returns `properties` and `blocks` in one body. Confirmed.
- **Which properties hold references**: `GET .../properties` gives `format: "objects"` for the reference properties. In this space that is 10 keys, including `assignee`, `backlinks`, `creator`, `created_in_context`, `last_modified_by` and `linked_projects`. `backlinks` is inbound and not an outgoing link. `creator` and `last_modified_by` name participants.
- **Target side**: the target object's read had no outgoing refs, even though it was linked to. Its inbound link is not returned as an outgoing one.
- **Rule used** (`crates/backend/src/links.rs`): outgoing refs are the string or array values of the `objects` properties except `backlinks`, `creator` and `last_modified_by`, plus the `object_id` of each `link` block. Duplicates are dropped, keeping the first. Unconfirmed: `created_in_context` is included under this rule, and inline text mentions of objects, which the spike did not create, are not covered.
- **Live test**: `crates/backend/tests/live_links.rs` (ignored). It creates two probes, links them, checks `object_node`, and archives them. Passed on 2026-12-06.
- **Cleanup**: the two manual spike objects were archived (`DELETE`, 200 each). Archived objects are in the space's Bin.

## Copy probes, live (scratch space, 2026-12-06)

Checked with `ANYHERD_TEST_SPACE` only. Every object created was archived afterward (200), and a search for `spike-` returned nothing.

- **Templates**: `POST .../templates` with `{"formatVersion":"2.0","kind":"template","template_for":"task","properties":{"name":...},"blocks":[...]}` returns 201 `{"id","type":"template","etag"}`. `GET .../templates?type=task` lists it, next to the space's built-in `Task` template (`default: true`).
- **Template applied on create**: `POST .../objects` with `"template": "<template id>"` returns 201 with an extra `template` object (`id`, `name`, `source: "request"`, `blocks_added`). The object's document then holds the template's blocks (a `checkbox` in the probe). Confirmed.
- **`template: "none"`**: 201, and the document has no blocks. Confirmed.
- **Collections**: `POST .../collections` with `{"name","items":["<object id>"]}` returns 201. `GET .../collections/{id}/objects` returns the member (`id`, `name`, `type`). Confirmed.
- **Queries**: `POST .../queries` with `{"name","type":"task"}` returns 201. `GET .../queries/{id}/objects` returns the objects of that type. Confirmed.
- **Files**: `POST .../files` as multipart with a `file` field returns 201 `{"id","name","mime_type","size"}`. `GET .../files/{id}/content` returns the same bytes. Confirmed.
- **Archive**: `DELETE .../objects/{id}` returns 200 for a template, a collection, a query, a file, and a task. Confirmed.
- **Without `Anytype-Version`**: template create, collection create, query create, file upload and the blocks read all returned the same status (201, 201, 201, 201, 200) as with it.
- **Not tested here**: see "Cross-space, live" below.
- **Backlinks, live (2026-12-06)**: after a kept object linked to a moved one, the moved object's read showed no `backlinks` key, with `include=properties,blocks` or with no include. `include=backlinks` is refused: "unknown value", allowed values `properties`, `blocks`. So the referrers of an object can't be read directly. Finding them means reading the links of every object in the source.

## Cross-space, live (scratch space `scratch term` and `Target scratch`, 2026-12-06)

Two empty spaces, both granted `readwrite`. Every object created was archived (200), and a search for the probe names returned nothing in either space.

- **Link from a target object to a source object**: a `link` block (`insert_blocks`) and a `linked_projects` property (`set_properties`) both fail with 400 `validation_failed`, "the ops would produce an invalid document — no op was applied". A moved copy cannot keep a link to an object in another space.
- **Collection in the target with a source object**: 400 `validation_failed`, "unknown collection items". Refused.
- **Collection in the target with a target object**: 201, and the members read back. Confirmed.
- **File re-uploaded into the target**: 201 with a new id (source and target ids differ). A file's id changes on a move, as an object's does.
- **Source file id in a target collection**: 400 `validation_failed`, "unknown collection items". Refused.
- **Not tested**: a link from a target object to an object in a third space, and a copy of a template across spaces.
- **Re-checked live, 2026-12-12** (`crates/move/tests/live_body_cross.rs`): a `link` block PATCHed into an object of the target that names an object of the source returns 400 `validation_failed` ("names no object in this space"), and nothing is stored (`object_node` refs stay empty). The reverse, source to target, is refused the same way. The same-space control is written (200) and read back as a stored reference.
- **Markdown links are not stored references (2026-12-12)**: a body written as `[text](anytype://object?objectId=ID&spaceId=SPACE)`, created with `POST .../objects`, is accepted in both directions and even within one space, and the markdown read returns the link. But `object_node` reports no outgoing refs for it, even within one space. So a markdown link is text, not a `link` block, and does not count as a body link.

Consequence for the design: a `link` block out of a moved copy must point at an object in the target space, or it must be dropped. A body link kept as a Reference is therefore written as text: the markdown link above, in the copy's body, which the API accepts across spaces (**Decided 2026-12-13**, open question 9, GitHub issue #165). Not yet run end to end: a live move with a body link kept as a Reference has not been run.

## Design points to confirm with the user

- Send `Anytype-Version: 2025-11-08` on every request, as DESIGN section 2 says, despite the v2 docs saying it is not needed? **Decided (2026-12-06): mandatory on the tested routes.** Live tests without the header returned the same status and body as with it, but the design keeps it as a requirement for now. Tested: whoami, spaces, types, properties, objects list, search, create, `PATCH set_properties`, object read with `include=properties,blocks`, archive. Also tried without the header, with the same results: file upload, template create, collection create, query create, and the blocks read (see "Copy probes, live"). Not tried: routes in a second space.
- `api_version` in config (DESIGN section 9) can be set to `2025-11-08`, which is the spec's `info.version`. Confirmed as a value; whether v2 uses it is the conflict above.

## Types and properties, create and archive, live (scratch term, 2026-12-06)

Spike for open question 5, GitHub issue #161. Run in `ANYHERD_TEST_SPACE` (scratch term) only, with the scoped key. Every probe name starts with `spike_`. The type and both properties were archived afterward (`DELETE`, 200). They were still listed in the space on 2026-12-07 and were deleted then (see the archive notes below).

- **Dry run**: `POST .../properties?dry_run=true` and `POST .../types?dry_run=true` return 200 with the would-be `created` list and write nothing. Confirmed.
- **Create property**: `POST /v2/spaces/{space}/properties` with `{"name":"spike prop a","key":"spike_prop_a","format":"text"}` returns 201 `{"id","key"}`. It appears in `GET .../properties`. Confirmed.
- **Duplicate name**: the same name with no `key` is refused, 400 `validation_failed`, "property key already exists", with a hint to reuse the existing property or pass another key. The spec's rule, confirmed.
- **Built-in key, camel case** (2026-12-15, live dry run in `<target-space-id>`, `POST .../properties?dry_run=true`, nothing written): a create with key `lastOpenedDate` is refused, 400 "property key already exists", because `last_opened_date` is taken by the built-in "Last opened date". A source type may name the built-in as `lastOpenedDate`, while the target lists it as `last_opened_date`. Step 0 maps such a key to the target's key before it compares (`core::schema::map_built_in_keys`, DESIGN section 7, step 0). Only a camel-case key whose snake-case form the target has is mapped.
- **Built-in key, two spellings** (2026-12-16, user report, consistent with the live reads above): the type document (`GET .../types/{key}`, `type_settings.property_definitions`) stores a built-in in camel case (`lastOpenedDate`), while the property list (`GET .../properties`) and the app show it in snake case (`last_opened_date`). The same built-in is meant, so a definition with the camel-case key is not a dangling reference. Step 0 matches the two spellings through `map_built_in_keys`.
- **Plural name** (2026-12-16, schema example and dry run in `<target-space-id>`, nothing written): the plural name is `type_settings.plural_name` in `GET .../types/{key}` (the app shows it as "Type plural name"). The create body takes a top-level `plural_name` next to `name` and `api_key`; `POST .../types?dry_run=true` with it returns 200. The copy reads the source's `plural_name` and sends it on create. Empty or absent means no plural name.
- **Section on a property definition** (2026-12-16, dry run in `<target-space-id>`, nothing written): `POST .../types?dry_run=true` with `property_definitions` entries `{"property","section":"featured"}` and `{"property","section":"hidden"}` returns 200 `{"key","dry_run":true}`, so the field is accepted. The dry run does not show the stored section. The copy sends `section` on create and on `add_property` (step 0). Stored: a live run of `step_zero_keeps_each_property_section_in_the_target` (2026-12-16, scratch spaces) created a probe type with a `featured` and a `hidden` property, and both the source and the copy read back with those sections. A new type also gets the built-in `created_date`, `creator` and `links`, with no section.
- **Create type**: `POST /v2/spaces/{space}/types` with the flat body `{"name":"Spike Type A","api_key":"spike_type_a","property_definitions":[{"property":"spike_prop_a"}]}` returns 201 `{"id","key","etag"}`. The type appears in the list, and `GET .../types/spike_type_a` returns the AnyBlock `object_type` document with `type_settings.property_definitions`. **Custom type creation works through the API**, which answers W15. The body field for the type's key is `api_key`, not `key`.
- **Create type with a missing property**: a `property_definitions` entry naming a property that does not exist creates it alongside the type, per the spec. Dry run only (`spike_prop_missing_x`, format `text`). Not created live.
- **Add property to a type**: `PATCH /v2/spaces/{space}/types/{key}` with `{"ops":[{"op":"add_property","property":"spike_prop_b","format":"text"}]}` returns 200 `{"id","key","etag","created":{"properties":[...]}}`. The name was unknown, so the op created the property. It appears in `property_definitions`. Confirmed. `format` is required only when the property does not exist yet. A dry run with `dry_run=true` on the same route returns 200 and writes nothing. Confirmed.
- **Archive type**: `DELETE /v2/spaces/{space}/types/{key}` returns 200 `{"id","key"}`. Confirmed.
- **Archive property**: `DELETE /v2/spaces/{space}/properties/{key}` returns 200 `{"id","key"}`. Confirmed.
- **Archive removes schema**: on 2026-12-07 a `DELETE` archive of `spike_type_a`, `spike_prop_a` and `spike_prop_b` returned 200, and a following `?permanent=true` returned 404 "it was removed". So the archive call already removed these three from the space. Whether archived schema is kept anywhere else was not checked. The live tests delete permanently anyway.
- **Permanent delete of schema**: `DELETE .../types/{key}?permanent=true` and `DELETE .../properties/{key}?permanent=true` returned 200 for the leftover test types and properties (2026-12-07), and the warning "1 type lists" on a property means a type still names it.
- **Not checked live**: `select` and `multi_select` options (`options` plus `create_missing_options`), the `section` and `position` fields of `add_property`, `update_property`, and whether a property on the type can be dropped with `remove_property`.

**What this settles for DESIGN section 7, step 0**: a missing type can be created with `POST .../types`, and a missing property with `POST .../properties` or with `add_property` on the type. Neither route needs the Anytype UI. Step 0 may now create types and properties after approval. The write must still follow the approval rule in DESIGN section 7.

## Step 0 executor, live (scratch term, 2026-12-06)

`crates/backend/tests/live_schema.rs` (ignored) plans step 0 for a probe type with `creation_steps` and runs it with `apply_schema_steps`. Result: `CreateProperty` for `move_probe_done` (checkbox), then `CreateType` for `move_probe_type` with that property. Reading the type back gives the same property definition. The probe type and property were archived in the same test run, and a listing afterward showed neither.

## Copy ids, live spike (2026-12-06)

Question: does a copy keep the source's object id? Checked in `ANYHERD_TEST_SPACE` (scratch term) and `ANYHERD_TARGET_SPACE` (Target scratch) with the scoped key. Every object was archived afterward and is in the Bin.

- **No copy route.** The v2 spec has no copy, duplicate, clone or import operation on objects. The only way to make a copy is to create a new object with `POST .../objects`.
- **Copy into the target**: `POST` in Target scratch with the source's type, name, `done: true` and the markdown body, `template: "none"`. Returns 201 with a new id. The copy reads back with the name, the `done` value and the body. Confirmed.
- **Copy within the source space**: the same `POST` in scratch term returns a third new id. Confirmed.
- **Client-supplied id is ignored.** A real `POST` in scratch term with `"id": "<existing id>"` and no name returned 201 with a new id. The dry run returned 200 and did not show the id. A body with `id` and `name` is refused with 400 `"name" is not allowed` in the document form, so the name must go in the shortcut form. Confirmed: the API assigns the id on create.
- **Not checked**: copies of a source's own block tree (links, custom blocks, files). The copies above were built from the name, properties and a markdown body, not copied from the source's blocks. The source's `source_object` and `creator` are not carried over.

## Block structure, live (scratch spaces, 2026-12-07)

- A body with a `##` heading, a paragraph with bold and a link, a nested bullet list, a numbered list, a fenced code block, a blockquote and a horizontal rule was created with `template: "none"` in `<source-space-id>`. Its `?format=md` read was then used as the markdown of a copy in `<target-space-id>`. Both reads have 15 lines, and they match line for line once trailing spaces are stripped. The probe objects were deleted (`permanent=true`).
- **Trailing spaces**: the copy's read had a trailing space on each line that the source's read did not show, so the two are not byte-identical. Not known whether the API stores them or the read adds them. Harmless for rendering, but a copy is not exact.
- This is a markdown round trip. Copies built from the source's block tree (link blocks, custom blocks, files) are still not checked.

Conclusion: a copy always gets a new id, in the target and in the same space. The move log must map old id to new id, as DESIGN section 7 already says.


## Copy and link write routes, code only (2026-12-06)

Used by the copy executor (`anyherd_move::exec`). Written from the spike results above, not yet run against the live API in this form. Rule 6 holds: each route is one recorded above.

- **Create a copy**: `POST .../objects` with `{"type","name","template":"none","properties":{...},"markdown":"..."}`. The copy spike sent the type, name, a `done` value and the markdown body with `template: none`. Whether the scalar properties go under `properties` or at the top level is **not yet checked**. The code uses `properties`, as the shortcut form lists it. Check with a live create in `ANYHERD_TEST_SPACE` before relying on it.
- **Write a reference list**: `PATCH .../objects/{id}` with `{"ops":[{"op":"set_properties","set":{"<key>":["<id>", ...]}}]}`. The same shape as the confirmed `linked_projects` write (Links, live), with several ids. **Not yet checked with more than one id.**
- **Not built**: copies of body links (`link` blocks), templates, files, collections and queries. The executor refuses a move that needs them.

## Markdown read, live (scratch term, 2026-12-06)

- `GET .../objects/{id}?format=md` returns a JSON envelope, not plain text: `{"etag","id","type","markdown"}`. The Markdown body is the `markdown` string. The earlier copy read took the whole envelope as the body, so a copy's body held JSON. `HttpBackend::object_markdown` now returns only the `markdown` field.
- This resolves the content-type conflict noted in "M1 close-out": the response is JSON.

## Backlinks by search, live (scratch term, 2026-12-06)

- **A read has no backlinks.** `GET .../objects/{id}?include=properties` on an object that another object links to returns no `backlinks` key. The earlier note in "Copy probes" still holds.
- **Backlinks by search.** `POST .../search` with `{"filters":[{"operator":"or","filters":[{"property":"<key>","condition":"contains","value":"<id>"}, ...]}]}` returns the objects whose `<key>` property holds the id. Confirmed with `linked_projects`. The value is a quoted string in the filter tree. The compact `key=value` form does not take a bare id (400).
- **`type` is not a link.** A filter on the `type` property is read as a type reference and fails with 400 ("type ... not found in space") when the value is an object id. `type` is therefore left out of the outgoing reference keys (`core::props::reference_keys`).
- **Used by** `HttpBackend::referrers` and the preview's "Linked from" line.

## Mentions, live (scratch term `<source-space-id>` and Target scratch `<target-space-id>`, 2026-12-06)

A mention is an inline object reference in a paragraph's text, written as markup: `<mention object_id="<id>">Name</mention>`. The UI creates it. The read returns the markup in the block's `text`, and `?format=md` returns only the name as plain text, so the ID is lost in the markdown. Probes were created and permanently deleted in both spaces. The manual objects were only read.

- **Read**: the source object `Manual move - Task three` in `<source-space-id>` has no mention. The target copy `Manual move - Task one` in `<target-space-id>` (made by hand in the UI) has a paragraph whose text is the markup above, naming the source space's `Task three` by its source id. `linked_projects` and `backlinks` stay empty.
- **Same-space mention, `insert_blocks`**: `PATCH .../objects/{id}` with `{"ops":[{"op":"insert_blocks","blocks":[{"type":"paragraph","text":"<mention ...>...</mention>"}]}]}` returns 200. The block reads back with the same markup.
- **Same-target mention, `insert_blocks`**: 200, reads back the same way.
- **Cross-space mention, `insert_blocks`**: 400 `validation_failed`, "mention target ... names no object in this space — not synced, or never here — and is written as it stands" (the issue path is the mark's `param`). Nothing was written. This is the same refusal as a cross-space `link` block (see "Cross-space, live").
- **Cross-space mention, create from markdown**: `POST .../objects` in `<target-space-id>` with `"markdown"` containing the cross-space markup returns 201. The block reads back with the same `object_id` (the source id). The markdown read returns the name as plain text.

Consequences for the design (DESIGN section 7, step 7):
- A cross-space mention can be written through the create route with markdown, but not through a block write. A copy made by `create_object` with the markup in its markdown keeps the link. Any other write path is unverified.
- A copy's markdown must come from the source's blocks, not from `?format=md`, or the mention's ID is lost. The reader must parse the mention markup.
- A mention to an object that moves is rewritten to the copy's id, the same rule as a `link` block. A mention to an object that stays in the source is the Reference case. The API accepted it on create, but the importer note says it "resolves it, or writes the sentinel": it may change later, and this was not checked after a sync.
- Not checked: whether the cross-space mention survives a later write to the same object, and a mention to a third space.

## source_object write, live (scratch spaces `<source-space-id>` and `<target-space-id>`, 2026-12-09)

Spike for open question 12, GitHub issue #168 (template rule). Probes only; all were permanently deleted (200 each).

- **Set on create, same space**: `POST .../objects` with `"template": "none"` and `"properties": {"source_object": ["<template id in the same space>"]}` returns 201. The read gives `source_object` holding that id. The body has no blocks: the template's blocks are not applied. Confirmed.
- **PATCH, same space, source template**: `set_properties` with `{"source_object": ["<id>"]}` returns 200. The read holds the id, and the body has no blocks. Confirmed.
- **PATCH, same space, target template**: a copy in `<target-space-id>` with `source_object` set to a template in `<target-space-id>` returns 200 and reads back that id. Confirmed. This is the case the template rule needs.
- **PATCH, cross space**: a copy in `<source-space-id>` with `source_object` set to a template in `<target-space-id>` returns 400 `validation_failed`: "names no object in this space ... is kept as it stands; the importer resolves it, or drops it". Nothing is written. Confirmed refusal, as expected.
- **Warning on the type**: a PATCH on a `task` returns a warning that `source_object` is "not on type task". The value is stored and served, but type-scoped search and queries over `task` refuse the key, and the type's default columns omit it. Fix per the warning's hint: list it on the type with `add_property` (`GET /v2/schemas/ops/add_property`). Not yet checked whether the same warning comes with a set on create; the create response's warnings were not printed.
- **Not checked**: whether a template's `default` flag can be set (no route recorded). Resolved below.

## Default template, live (scratch space `<source-space-id>`, 2026-12-09)

Route found in the spec's type schema (`GET /v2/schemas/type`): `PATCH /v2/spaces/{space}/types/{key}` takes `default_template` as a flat field, and an empty string clears it. A probe type `spike_default_type` was created in `<source-space-id>` and archived and deleted afterward, with its three probe templates permanently deleted.

- **Set**: `PATCH` with `{"default_template": "<template id>"}` returns 200. The type document then has that id as `default_template`, and the template row from `GET .../templates?type=<key>` shows `default: true`. Confirmed.
- **Only one default**: setting a second template moves the default to it, and the first row reads `default` as absent. Confirmed.
- **Clear**: `PATCH` with `{"default_template": ""}` returns 200, and the type document no longer has the field. Confirmed.
- **Wrong type is accepted**: `PATCH` with the id of a template made for `task`, on a type that is not `task`, returns 200 and sets it as the default. The API does not check that the template belongs to the type. So the move must check `template_for` before it sets a default.
- **Cleanup**: archiving the type removed it; a later permanent delete returned 404, as in the earlier schema notes.

## Body link and template spikes, live (scratch spaces `<source-space-id>` and `<target-space-id>`, 2026-12-09)

Probes only; every one was permanently deleted (200 each).

- **Template property values reach copies**: a template created with `"properties": {"done": true}` stores `done` (it reads back `true`), and a task created with `"template": "<that template>"` reads `done: true` too. The value is replicated. The API warns that `done` is not on type `template`, as before, so the same caveat applies. Confirmed.
- **Template's type link**: a template reads a system property `target_object_type`, holding the type's id. A task created from a template gets `source_object` set to the template id (already recorded). Neither is a link to copy by hand.
- **Same-space link block in a copy, `PATCH`**: `insert_blocks` with `{"type":"link","object_id":"<id in the same space>"}` returns 200, and the read shows the link block. Confirmed, in both spaces.
- **Link to another space, `PATCH`**: `insert_blocks` with a link to an object in the other space (either direction) returns 400 `validation_failed`, "link object ... not in this space". Nothing is written. Confirmed refusal.
- **Document form with `name`**: a `POST .../objects` body with `name` at the top level is refused (400, "name is not allowed"). This is the same rule as before: the name goes in the shortcut form. Not used for copies, because the `PATCH` route above works.
- **Copy order implied**: a copy's link blocks can only point at copies that already exist in the target. The copy must create its targets first, then insert the link blocks. A cycle of links needs a second `PATCH` after all copies exist.

## Preview of an archived object, live (2026-12-09)

Run in `ANYHERD_TEST_SPACE` (scratch term) only. A probe `spike_bin_preview_probe` (type `task`, `template: none`, with a markdown body) was created, archived with `DELETE` (200), and read. It was then deleted with `?permanent=true` (200), and a GET afterward returned 410.

- **Archived in the Bin**: the probe appeared in `POST .../search` with `is_archived=true`.
- **Markdown read**: `GET .../objects/{id}?format=md` on the archived object returns 200 with the body and a leading `# <name>` heading, the same shape as for a live object. The preview can show it.
- **Plain GET**: `GET .../objects/{id}` returns 200.
- **Properties read**: `GET .../objects/{id}?include=properties` returns 200. Whether `is_archived` appears in it was **not confirmed** by this run: the check parsed the response shape from memory and the result is unreliable. The earlier note ("Archived state on read") stands until a run checks the field directly.
- **Not checked**: `object_node` and `referrers` on an archived object, and an archived image or file (the 5xx path).

## Bin references on the copy, live (2026-12-10)

Run in `ANYHERD_TEST_SPACE` (scratch term) only. A root `spike_bin_refs_root` held a mention of an archived object and a body link to another archived object. Both targets were archived with `DELETE`, then read by `input::build_plan` with the scoped key. Nothing was written to the target space.

- **Plan**: only the root moves. Both archived targets are in `in_bin` and `dropped`, and neither is asked about.
- **Recorded kinds**: `vias_of` on the root gives a `Via::Mention` to the mentioned target and a `Via::BodyLink` to the linked target. These are the kinds the copy screen lists under "Mentions of Bin objects" and "Links to Bin objects".
- **Existing live test**: `a_link_to_an_object_in_the_bin_is_dropped_and_not_moved` passes with the same objects.
- **Cleanup**: the root and both targets were permanently deleted (200), and each GET returned 410.
- **Not run**: the copy screen itself. It was checked by unit tests with the same data.

## Note objects have no name in search, live (2026-12-10)

Run in `ANYHERD_TEST_SPACE` (scratch term) on objects created with `POST .../objects`.

- **Task**: created with `name` and a `markdown` body, the name is the heading (`# <name>`) and search rows carry it as `name`.
- **Note**: created with the same body, the name is not kept as a name. The `name` text appears as the first paragraph block, the markdown read has no heading, and search rows return an empty `name`. The object's properties hold no `name` key either.
- **Effect**: note objects, live or in the Bin, show without a name in lists. The app falls back to the id in the review and error text, but the object list shows an empty name.
- **Not decided**: whether a note's name should be set another way (a different create form or a property). Until it is, the app needs a fallback for notes.
- **Decided 2026-12-10**: the display shows the first line of the body for a nameless object, cut to 40 characters, as ADR-0025 says. The Markdown read supplies it. Checked against the live reads above (`TEST Live: Groceries` gives that line as its label).

## Block order, live (2026-12-11)

Run in `ANYHERD_TEST_SPACE` (scratch term) only. Two probes, a task and a note, were created, edited and deleted with `?permanent=true` (200 each). Nothing was written to the target space.

- **Schema** (`GET /v2/schemas/ops/insert_blocks`): `insert_blocks` takes `after`, `before` or `inside` (a block id, or a unique suffix), or `position` (`first` or `last`) when none is given. `after`/`before` are refused together with `position`. `GET /v2/schemas/ops/delete_block` takes `id` (or `match`) and `recursive`.
- **`after`, live**: `PATCH` with `{"ops":[{"op":"insert_blocks","after":"<block id>","blocks":[{"type":"link","object_id":"<same-space id>"}]}]}` returns 200 and the link reads back directly after that block.
- **`before` with `delete_block`, live**: one `PATCH` with `[insert_blocks before <paragraph>, delete_block <same paragraph>]` returns 200 (`blocks_added: 1`, `blocks_removed: 1`). The link takes the paragraph's place and the paragraph is gone.
- **Without a position** (the first link write, see "Copy and link write routes"), the block is added at the end of the document.
- **Read order, live (2026-12-14, read only)**: `GET .../objects/{id}?include=properties,blocks` on `manual-v1-ref-mention-far` in `<source-space-id>` returns the blocks in document order: the three property blocks, the heading, the divider, then a `link` to `target-1`, the paragraph with the cross-space mention, and a `link` to `target-2`. That is the order the Anytype app shows. The markdown read has no link blocks to another space, so the TUI, which adds them after the text (`append_missing_links`), takes their position from this read: each one goes after the body line of the text or divider block before it (`place_unseen`, `crates/core/src/body_link.rs`). Built, not checked in the TUI.
- **Divider, markdown and block read, live (2026-12-14, read only, `<source-space-id>`)**: the same object's `format=md` writes the divider as a rule line (` --- `, between `## Details` and the paragraph). Its block read has the divider as `{"type":"divider"}` between the heading and the first `link`. Before the fix, `body_blocks_from_read` dropped the divider, so the first link was placed after the heading, above the rule. Now a divider is `Block::Rule`, and `place_unseen` anchors it to the next rule line in the markdown. Checked by unit tests only; the TUI view is not yet checked.
- **Reference mention, live (2026-12-14)**: a copy written with `<mention object_id="...">` to an object of the source space reads back fine, but any later `PATCH` of that copy is refused with 422 ("contains content the AnyBlock format cannot fully represent – a PATCH would drop it; edit it in the app"). The test `a_copy_with_a_reference_mention_accepts_a_later_edit` reproduced it before the fix. The copy now writes a Reference mention as plain text, so no mention to the source is stored; the later edit is accepted (live, same test, passes).

## Permanent delete of an app-created object (live, 2026-12-20)

- The Bin's permanent delete maps a 403 whose body has `code` set to `not_created_by_this_key` to `BackendError::NotCreatedByKey`, so the TUI can name the object (`crates/backend/src/http/writes.rs`). Any other 403 keeps its status text.
- **Checked live 2026-12-20** in `<source-space-id>` (scratch term): `DELETE .../objects/{id}?permanent=true` on an object in the Bin, named `this-anytype-manual-object` and made in the app, returned **403** with a top-level `code` of `not_created_by_this_key`. The body is `{"status":403,"code":"not_created_by_this_key","message":"permanent deletion is limited to objects this API key created, and no API key is recorded as this object's creator (created by the Anytype app or before provenance existed). ...","issues":[...]}`. The object stayed in the Bin. The mapping matches this shape.
- The 2026-12-07 scratch-space note recorded the 403 only as a summary; the raw body was not kept, so this 2026-12-20 record is the first body check.
- **2026-12-12, clean-up of both scratch spaces**: 17 objects were permanently deleted with `DELETE .../objects/{id}?permanent=true` (5 active and 9 in the Bin of `<source-space-id>`, 3 active in `<target-space-id>`). Every call returned 200. All of them had been created by this key, so the 403 case is still unchecked.
- **Bin listing paging** (2026-12-12): `POST .../search` takes `limit` and `offset` in the query string. Sent in the body, `offset` is a 400 (`unknown field "offset"`).

## Template copy, live (scratch space `<source-space-id>`, 2026-12-12)

Probe of a copy of the space's `Task` template. Two copies were created with `POST .../templates` and both were archived with `DELETE` (200). Neither was permanently deleted; they are in the `<source-space-id>` Bin, for you to delete.

- **Read the source with full ids**: `GET .../objects/{id}?include=properties,blocks&ids=full` returns the document: `kind: template`, `template_for`, `properties`, `blocks`. Without `ids=full` the block ids are compact labels, and the create warns about them.
- **Create**: `POST .../templates` with `{"formatVersion":"2.0","kind":"template","template_for":"task","properties":{"name":...},"blocks":<the blocks as read with ids=full>}` returns 201 `{"id","type":"template","etag"}`, with no warnings.
- **Read back**: the copy has `kind: template`, `type: template`, `template_for: task`, the new name, and blocks with the same content as the source's (same count, same fields apart from `id`). Confirmed.
- **Default**: a new template is not the default (`default` is absent on its row in `GET .../templates?type=task`). It becomes one only through `PATCH .../types/{key}` `default_template` (see "Default template, live").
- **Not checked**: whether the source's own property values (for example `done`) must be sent in `properties` to reach the copy. The earlier "Default template, live" probe showed that a template's values do reach its copies, so the copy sends the scalar values it reads.

## Body link blocks in the preview, live (scratch space, 2026-12-13)

Probe run in `<source-space-id>` (scratch term) and `<target-space-id>` (Target scratch) only. Three objects named `spike_linkcheck_*` were made, read and then permanently deleted.

- **Same-space link block**: `PATCH insert_blocks` with `{"type":"link","object_id":"<same-space id>"}` returns 200. The read with `include=properties,blocks` shows `type: link` and the `object_id`. Confirmed.
- **The same read's markdown includes it**: `GET .../objects/{id}?format=md` returns the link block as `[spike\_linkcheck\_near](anytype://object?objectId=ID&spaceId=SPACE)`. The name's underscores are escaped with a backslash. So a body link is in the preview's text. The preview was hiding it because the renderer did not read the escapes (`crates/tui/src/markdown`, fixed 2026-12-13).
- **Link to a target-space object**: `PATCH insert_blocks` from a `<source-space-id>` object to an object in `<target-space-id>` returns 400 `validation_failed`, "names no object in this space". The link is not stored. A link block in a source object therefore points only at an object in the source space.

## Link block style, and link blocks to another space, live (scratch spaces, 2026-12-13)

Probe in `<source-space-id>` only. Two objects and a root were made, read, then permanently deleted.

- **Style fields are stored**: `PATCH insert_blocks` with `{"type":"link","object_id":"<same-space id>","card_style":"card","icon_size":"small"}` returns 200. The read with `include=blocks` returns both fields. A link block sent without them reads back with neither field, which is the default style. Confirmed.
- **Markdown read leaves out a link block to another space**: a source object whose link blocks name objects in `<target-space-id>` (made in the app, `manual-v1-ref-mention-far`) reads with `format=md` as its paragraph only. The two link blocks are not in the markdown. The block read keeps them, with `warnings` saying the target "names no object in this space". So the preview adds those links from the block read (`crates/tui/src/runtime/locate.rs`, `append_missing_links`).
- **The copy keeps the style**: `place_body_link` sends `card_style` and `icon_size` from the source's link block, when the source has them (`crates/backend/src/http/writes.rs`).

## Block copy, live (scratch spaces, 2026-12-14)

Spike run from a throwaway PowerShell script, in `<source-space-id>` and `<target-space-id>` only. Probes `spike-blocks-*` were archived and permanently deleted afterward. Nothing else was touched.

Source shape, as in the `manual-v1-root-move` fixture: three paragraphs, a same-space link block, one paragraph. Built by one `PATCH insert_blocks` with the blocks in order.

- **Block by block**: the same five blocks, built by one `PATCH insert_blocks` in `<target-space-id>` with a link to a same-space object there, read back as five blocks in the same order and types. Confirmed.
- **Markdown**: `POST .../objects` with `markdown` set to `Alpha line one\nBeta line two\nGamma line three\n\nANYTERM-BODY-LINK-0\n\nDelta line four` (the shape `copy_markdown` writes) reads back as **three** blocks. The first three lines are one paragraph block with the newlines kept in its text, the token is its own paragraph, and the last line is a paragraph. This is the split reported for `manual-v1-root-move`. Confirmed.
- **Consequence**: a single newline in a markdown body does not start a block. A copy that must keep one block per line is written block by block, as the calls above, not as markdown.

Second probe, the kinds of block a markdown body makes. Source `spike-kinds-src` in `<source-space-id>`, created from a markdown body with a heading, bold text, a second heading, two bullets, two numbered items, a code fence, a quote, a rule and a closing paragraph.

- **Block types read back** (`?include=blocks`, flat, no children in this probe): `heading_1`, `heading_2`, `paragraph` (bold kept as `**` in the text), `bulleted_list_item`, `numbered_list_item`, `code` (text only, no language set), `quote`, `divider` (no text). Eleven blocks for eleven source lines of content.
- **Re-insert, live**: the eleven blocks read back, with their `id` and `children` removed, were written in one `PATCH insert_blocks` into `spike-kinds-copy` in `<target-space-id>`. The copy reads back with the same eleven types and texts, in order. Confirmed. The response's `blocks_added` was empty, so the count comes from the read, not the response.
- **Schema** (`GET /v2/schemas/ops/insert_blocks`): `insert_blocks` also takes `markdown` in place of `blocks` (parsed into flat blocks, at most 256). `blocks` takes at most 256 items; one edit applies up to 512 ops, and an error in one refuses the whole edit. The copy writes in chunks of 256.
- **Not checked**: nested list items (the probe had none, so whether the read gives them as children is unknown); a `text` that holds a markdown link (`[text](anytype://...)`) written as a paragraph, which a Reference uses, is stored as text but has not been read back as a link; a full copy through `anyherd move` against the live spaces (the live tests have not been run for this change).
- **Spike scripts** are in the session scratch folder, not the repo. The probes were archived and permanently deleted in both spaces.

## Object icon, live spike (2026-12-18)

Question: how is an object's icon read and written? Read from `<source-space-id>` (scratch term) and written only to `<target-space-id>` (Target scratch). Every probe was permanently deleted.

- **Read**: a plain `GET .../objects/{id}` returns a top-level `icon` next to `blocks`, `properties` and `type`. `manual-v1-long-page` reads `"icon": {"format": "emoji", "emoji": "📰"}`. An object with no custom icon has no `icon` key. The Page type's icon (`GET .../types/page`, top-level `icon`) is `{"format": "icon", "name": "document", "color": "ice"}`. No icon is in `properties`, and `?format=md` does not carry it. Confirmed.
- **Create with an icon**: `POST .../objects` with the full AnyBlock document `{"formatVersion": "2.0", "properties": {...}, "blocks": [], "icon": {"format": "emoji", "emoji": "📰"}, "type": "page"}` returns 201, and the read-back has the same `icon`. Confirmed. The shortcut form refuses `name` at the top level (`property "name" is not allowed`), so the icon cannot be sent with the shortcut body.
- **Write on an existing object**: `PATCH .../objects/{id}` with `set_properties` and `icon_emoji` (`"📰"`) alone sets the icon to `{"format": "emoji", "emoji": "📰"}`. `set_properties` with `icon_name` (`"star"`) on that object gives `{"format": "icon", "name": "star", "emoji": "📰"}`: the named icon wins and the emoji is kept as a legacy value. `icon_name: null` is accepted (200), but the icon was not read back after it, so its effect is unknown. The read is the check, since `diff_stats` reports `properties_changed: 0` for these writes. Confirmed for the two writes above only.
- **Refused**: `set_properties` with `icon` (`unknown property key "icon"`), and a PATCH op named `set_icon` (`unknown op`). The op list in the 400 has no icon op.
- **Not checked**: an `icon` with `format: "color"` or `"file"`, and the `color` of a named icon. A copy of a source icon with a color is not covered yet.

## File block, live spike (2026-12-18)

Question: what does a page's file block look like, and can a copy write one that points at a file in the same space? Probe in `<target-space-id>` (Target scratch) only: a small text file uploaded, a page with no body created, the block written with `insert_blocks`, read back, then the page and the file permanently deleted.

- **Upload**: `POST .../files` as multipart with the file in a part named `file` returns 201 `{"id", "name", "mime_type", "size"}`. The id is the file object's id: `GET .../objects/{id}` returns `"type": "file"`. Confirmed.
- **Schema** (`GET /v2/schemas/object`): the block types `file`, `image`, `video`, `audio` and `pdf` take `object_id` (the file object's id) and optional `name`, `hash`, `mime_type`, `size`, `added_at` and `style`. A `bookmark` block also takes an `object_id`, which is not handled by the move (planned for a later release: "Bookmark blocks" in the roadmap).
- **Write**: `PATCH .../objects/{id}` with `{"ops": [{"op": "insert_blocks", "blocks": [{"type": "file", "object_id": "<file id>"}]}]}` returns 200 with one block created. Confirmed.
- **Read**: `?include=blocks` returns `{"id", "type": "file", "object_id": "<file id>"}`. The id is the same one written. Confirmed.
- **Markdown**: `?format=md` shows the file as a link, `[<name>](http://127.0.0.1:<port>/file/<file id>)`. The file id is in the link, so a copy's markdown holds its own file's id. Confirmed.
- **A file object's own body**: a file object's read has a body of its own, written by the API, whose first block is a `file` block pointing at the file itself, followed by a paragraph of file information. That block is the object's content, not a dependency, so the backend does not count it (`links::node_from_read`). Confirmed on the scratch file.
- **Consequence**: a file block whose file is in the source space is refused by the target (the same 400 as a cross-space link), so the file must be moved with the page. The move copies the file first, then writes the block with the copy's id.

- **Live check, move (2026-12-18)**: a page with a text paragraph and a file block, moved from `<source-space-id>` to `<target-space-id>`, with the file. Two objects moved, verify passed, the copied page's block and markdown link point at the file copy, and the bytes match (21 bytes). Both originals were archived and then restored, and the fixtures were deleted.

## Rate limit, live (2026-12-19)

- **Documented** (`https://developers.anytype.io/docs/guides/fundamentals/rate-limits`, "Rate Limit Configuration"): burst rate limiting, a burst of 60 requests, then 1 request per second until the burst recovers. A 429 has the body `{"code": "rate_limit_exceeded", "message": "Rate limit exceeded", "object": "error", "status": 429}`. The docs also name `ANYTYPE_API_DISABLE_RATE_LIMIT=1`, set before Anytype starts, to turn the limit off. `Retry-After` is not documented. The spec's shared `RateLimited` response is described as a write limit, so the docs do not settle whether reads count.
- **Reads**: `live_rate_limit` (2026-12-19) found no 429 in 500 unpaced reads after a 60-second pause. Reads are not limited at that rate.
- **Writes** (`live_rate_limit`, `the_write_limit_is_measured_in_the_scratch_space`, 2026-12-19, scratch space `<source-space-id>`, after a 60-second pause):
  - Burst: 62 creates succeeded in 2.6 s before the first 429.
  - The 429 has no `Retry-After` header. Its body is `{"object":"error","status":429,"code":"rate_limit_exceeded","message":"You have reached maximum request limit."}`. The code matches the documented one; the message does not.
  - A read sent straight after the write 429 succeeded, so the write limit does not block reads.
  - Recovery: the first create after the 429 succeeded after 565 ms, with 250 ms polling.
  - Sustained, 10 creates at each spacing: 1000 ms, 0 got a 429; 500 ms, 5 got a 429; 250 ms, 8 got a 429. That matches a sustained rate of one write per second.
  - All 83 objects made were archived and then deleted for good, with no failed step. (That run archived each object first. The probe now makes one permanent delete per object, which the API allows for objects this key made.)
- **Reply seen**: the 429 text in the logs (`rate limited (You have reached maximum request limit.)`) is the message from the write probe above, with `rate_limit_exceeded` as the code.
- **Observed**: a burst of creates in one run failed at the 38th to 60th request (`live_paging`), which matches the documented burst. The limit stayed in force across reruns made minutes apart, because those runs sent more than one request per second. The `Retry-After` header was not recorded, so it is not known whether the API sends one.
- **Client** (`crates/backend/src/http/pacing.rs`, `HttpBackend::send`): only writes take a token from a bucket with capacity 60 that refills at 1 per second. Reads, searches (POSTs that only read, sent through `search_json`) and downloads are sent at once. Every request is retried on a 429: after 1, 2, 4, 8 and 16 seconds (a `Retry-After` in seconds raises the wait, up to 30 seconds), up to 6 sends in all. The last 429 is then reported as before. The retry count and waits are guesses. `crates/backend/tests/live_rate_limit.rs` measures the burst, the recovery and the sustained rate, so the values can be checked. The numbers above come from the raw probe in `live_rate_limit.rs`, which does not use the pacer.
- **Not covered**: the pairing request (`pairing.rs`) has its own client and no retry.

## Write limit on app 0.58.0.0 (live, 2026-12-23)

- **App**: `Anytype.exe` file version 0.58.0.0 (the user reports the app as 0.58.0, build 2026-12-16 UTC). The running processes started on 2026-12-21 at 08:32, after an update. The 2026-12-19 writes were made on an app version that was not recorded.
- **Live write test**, `the_write_limit_is_measured_in_the_scratch_space`: 150 creates after a 60-second pause, with no 429. On app 0.58.0.0 the test passes in that case. The later re-run is in "Anytype app version".
- **Timed burst** (spike, not in the repo): 300 creates after a 60-second pause, with no 429. They took 48.2 s, about 6 per second, against the documented 1 per second after the burst of 60. Median create latency 203 ms, slowest 391 ms.
- **Uncapped run**, stopped by its owner after about 30 minutes: about 2000 creates, with no 429.
- **Earlier record**: on 2026-12-19 the probe got a 429 after 62 creates in 2.6 s, about 40 ms per create. The 2026-12-23 creates were about five times slower and were not limited.
- **Permanent deletes in the uncapped run**: in a one-off cleanup, about 800 permanent deletes returned 403 `not_created_by_this_key`, even though this key made the objects. The cause is not known and was not reproduced. The objects were removed when the owner deleted the scratch space on 2026-12-24.
- **Not settled**: whether the app now applies a larger or time-based limit, or none. The latency change suggests a different server behaviour, but the cause is not known. A later probe would need a recorded app version and a larger burst to find a ceiling.
- **Consequence for pacing**: on this build the write benchmark does not reach a 429, so the burst size, refill rate and retry waits in `pacing.rs` cannot be checked against it. They stay as recorded in the 2026-12-19 section.

## File upload of bytes the space already holds (live, 2026-12-20)

Question: what id does `POST /v2/spaces/{space_id}/files` return when the space already holds a file with the same bytes? Probe: `crates/move/tests/live_file_upload.rs`, in `<target-space-id>` only, with four uploads and then a permanent delete of each distinct id.

- **Same name, same bytes** (a second upload): 201 with the **same id** as the first. No second object.
- **Other name, same bytes**: the same id again. The name does not make a new object.
- **Same name, other bytes**: a new id.
- So a file object's id follows its bytes within a space, and an upload of bytes the space holds returns the existing object. This matches the move logs: the file copy was `bafyreicq6aq…` in the runs of 1797793971 and 1797800735, from two different source files.
- Not probed: the name the existing object keeps after an upload under another name, and whether an archived file with the same bytes is returned or revived.
- Effect on a move: a file whose bytes the target holds cannot be copied as a second object. A `c` on such a file logs `copy`, and the target still holds one file (ADR-0037).
- Still true: a re-upload into a different space gets a different id (line "File re-uploaded into the target" above).
- **HTTP 409 on a permanent delete of a file (once, 2026-12-20, not reproduced)**: the cleanup of `live_file_reuse` archived a target file (`is_archived: true`), and its `DELETE ...?permanent=true` returned 409. The cleanup logs only the status, so the body was not kept. Read on the same object afterward: `GET` 200, still archived. A direct `DELETE ...?permanent=true` then returned 200 `{"id", "type": "file", "permanent": true}`. Two later runs of `live_file_reuse` deleted all four of their objects with no 409. The cause is not known. A plausible reading is a permanent delete sent before the archive had settled, but that is a guess. The sweep now logs the response body of a failed delete (its `cleanup:` line shows `HTTP <status>: <body>`), so a recurrence will show the reason.

## Live test runs (history)

- **2026-12-31, desktop app** (app 0.58.0: `Anytype.exe` file version, app started 2026-12-31
  13:49), on the branch for issue #34 (the IDs view), in `anyherd-test-source` and
  `anyherd-test-target`. Targeted run of `preview_live` only, not serial: 2 ran, 2 passed.
  `the_preview_names_links_and_backlinks` now also checks the type id, the property keys and the
  ids of the linked objects. No probe object was left in either space, active or in the Bin.
- **2026-12-26, headless server on 127.0.0.1:31012, with the Anytype desktop app running at the same time** (app 0.58.0.0: `Anytype.exe` file version, app started 2026-12-26 12:46). The headless server is anytype-cli v0.5.4 (build 2026-11-17), read with `anytype --version` in WSL, running `anytype serve` since 2026-12-26 13:30; it has no separate server version. Scratch spaces `anyherd-test-source` and
  `anyherd-test-target`, created through `POST /v1/spaces` (one-off, approved; ADR-0023 keeps
  v1 out of the code). Full `cargo test --workspace -- --ignored --test-threads=1` with the
  fixture ids exported. Three tests failed; every other live test passed:
  - `object_list_paging_is_timed_in_the_scratch_space`: after 101 objects were created and
    removed, 43 of them were still missing from the paged list. The 101 creates and the paged walk
    of 2 pages (101 distinct objects) passed. Cause not known.
  - `the_permanent_move_deletes_the_originals_for_good_after_the_backup` and
    `the_preview_names_links_and_backlinks`: HTTP 429 on `POST /v2/spaces/{s}/objects`. The
    headless server has a write limit that the desktop app did not show in the 2026-12-24 run.
    Not measured.
  - Status: the headless path works for reads and writes; the three findings are open.

Dated results of full and targeted live runs. They were made on the maintainer's
scratch spaces, named "scratch term" (`<source-space-id>`) and "Target scratch" (`<target-space-id>`).
The live tests now find their spaces by name (docs/LIVE-TESTS.md). The counts and
the fixes below stay as they were recorded.

- 2026-12-12, after the file mention fix (`mention::unlink`), serial, on
  the v1 work branch: 51 passed, 0 failed. The three template tests
  (`live_templates.rs`) were added the same day. An earlier run that day, before the
  file and link-block tests existed, was 45 passed. Another, earlier that day, was
  42 of 42; its fixes were the read-back title and description handling
  (`body_link::content_of`).
- 2026-12-14, after the block-by-block copy change (`copy_blocks`,
  `Backend::write_blocks`), serial: 53 ran, 50 passed, 3 failed.
  - `list_by_name_prints_the_fixture_once_with_its_space` failed because the source
    space held three objects named `anyterm-fixture-backup-root`. Fixed on 2026-12-19:
    the extra copies were archived to the Bin, not deleted.
  - Two mention tests in `live_mention.rs` failed. Both also failed before the copy
    change. The first expected a Reference mention to stay a mention in the copy; the
    copy writes it as plain text. The second failed at the planner.
  - Rerun on 2026-12-19: both mention tests passed.
- 2026-12-19, serial, on the v1 work branch, after the probe keys in
  `live_schema.rs` were stamped per run: 57 ran, 56 passed, 1 failed.
  - `the_request_limit_is_measured_with_reads` (`live_rate_limit.rs`) expected a 429
    after 500 unpaced reads, and none came. The records say reads are not limited at
    that rate (this file, "Rate limit, live", 2026-12-19). The test now sends 500 reads
    and fails on any 429. Rerun: passed in 2.6 s, no 429.
  - After a clean of both scratch spaces and a fixtures recreate, all 57 passed.
- 2026-12-20, serial, on the lint and refactor branch, after the
  function-size refactor: 57 ran, all passed.
- 2026-12-20, serial, on the CLI split branch: all 59 `#[ignore]` tests
  passed, with no skipped line and no panic. It included `live_verify.rs` and
  `log_live.rs`, added that day.
- 2026-12-20, targeted run of the delete and Bin paths (`live_delete`, `live_bin`,
  `live_backup`, and the TUI `live_tests` filter with 9 tests): all passed.
- 2026-12-20, a manual request on an object made in the app, a permanent delete,
  returned 403 `not_created_by_this_key`. The object stayed in the Bin. The body has
  a top-level `code`, as the mapping reads it (see "Permanent delete of an app-created
  object" above). No test covers this.
- 2026-12-12, both scratch spaces were emptied at the owner's request, including the
  Bin, and the three fixtures with them. The next run recreated the fixtures.

## v1 fallback reference (history)

Use only if a v2 route is missing. Source: the v1 reference, `https://developers.anytype.io/docs/reference` (version `2025-11-08`, pages `/docs/reference/2025-11-08/<slug>`). Checked 2026-12-12 against those pages.

- Routes, all found on the reference pages: `GET /v1/spaces`, `GET /v1/spaces/:space_id`, `GET /v1/spaces/:space_id/objects`, `GET|POST /v1/spaces/:space_id/objects`, `GET|PATCH|DELETE /v1/spaces/:space_id/objects/:object_id` (delete archives), `GET|POST /v1/spaces/:space_id/types`, `GET /v1/spaces/:space_id/types/:type_id`, `GET /v1/spaces/:space_id/properties`, `GET /v1/spaces/:space_id/properties/:property_id`, `POST /v1/spaces/:space_id/files` (multipart, `file` field), `POST /v1/search`. The reference also lists routes the notes do not use: properties create, templates, tags, lists, members, chat, file download and delete.
- v1 `GET .../objects/:object_id` documents "the complete set of blocks" and does not mention a markdown body or a `properties` field. Unchanged.
- v1 create and update bodies are described in prose only, with no schema. Create names: name, icon, description, body content (Markdown allowed), source URL (bookmarks), template identifier and `type_key`. Update: "the payload must include the details to be updated". Field names beyond these are unverified.
- The v1 pages do not mention the `Anytype-Version` header or the base port.
- **Live, 2026-12-12 (`127.0.0.1:31009`, scratch space `<source-space-id>`):** every v1 route in the list above returned **403** with an empty body, with and without `Anytype-Version`. The same key returns 200 on `GET /v2/spaces`. So v1 is not reachable with the paired v2 key. The project holds only a v2 key, so v1 is checked against the reference docs only, and no v1 live test is planned. The v1 routes are the same as the reference's, with the version segment in the link (`/docs/reference/2025-11-08/...`). Nothing was created on the server, since the 403s were on all the write routes too.

**Spike, v1 pairing and reads, 2026-12-18 (reading only; no live call, no code).** Sources: the v1 reference pages and the v1 OpenAPI file `https://raw.githubusercontent.com/anyproto/anytype-api/main/docs/reference/openapi-2025-11-08.yaml`. The file is the source for the schemas, since the reference pages render no field tables.

- `POST /v1/auth/challenges` (`create_auth_challenge`). Header `Anytype-Version` required (default `2025-11-08`). Body `CreateChallengeRequest`: `app_name` (string, not required). 201 `CreateChallengeResponse`: `challenge_id` (string). 400 `ValidationError`, 500 `ServerError`. No security scheme: the call needs no key. The desktop app shows a 4-digit code.
- `POST /v1/auth/api_keys` (`create_api_key`). Header `Anytype-Version` required. Body `CreateApiKeyRequest`: `challenge_id` (string) and `code` (string, the 4-digit code), neither required in the schema. 201 `CreateApiKeyResponse`: `api_key` (string). 400, 500. No security scheme.
- `GET /v1/spaces` (`list_spaces`). Header `Anytype-Version` required. Query `offset` (integer, default 0) and `limit` (integer, default 100, max 1000). 200 `PaginatedResponse-Space`: `data` (array of `Space`) and `pagination` (`PaginationMeta`). 401 `UnauthorizedError`, 500. Security `bearerauth`. This entry came from a model summary, not the verbatim file, so check it before use.
- `GET /v1/spaces/{space_id}/objects` (`list_objects`). Header `Anytype-Version` required. Path `space_id`. Query `offset` and `limit` as above. 200 `PaginatedResponse-Object`. 401, 500. Security `bearerauth`. The description names filters such as `?type=page`, but the file defines no filter parameters.
- Shared schemas: `Object` (`archived`, `icon`, `id`, `layout`, `name`, `object`, `properties`, `snippet`, `space_id`, `type`). `PaginationMeta` (`has_more`, `limit`, `offset`, `total`). `Space` (`description`, `gateway_url`, `icon`, `id`, `name`, `network_id`, `object`). Error bodies `code`, `message`, `object`, `status`.
- Base URL: `http://127.0.0.1:31009` (the `servers` block). Bearer scheme `bearerauth`, JWT format.
- Differences from v2 to check before any use: the guide sends `Anytype-Version` only on the auth calls, but the spec marks it required on every v1 route. The v1 spec has no `ids` or `include` parameters, so template and block reads are not covered by v1. Field-level types for the create and update bodies are not in the spec.
- **Not settled:** whether a v1 challenge issued from Anyherd pairs a key that v2 routes accept, or whether v1 keys work on v1 routes (the 2026-12-12 run got 403 with the v2 key). A live pairing needs a 4-digit code from the desktop app, so it needs the owner present and a go-ahead before it runs.
