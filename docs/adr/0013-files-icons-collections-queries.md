# ADR-0013: Files, icons, collections and queries

- Status: Accepted
- Date: 2026-12-07 (collections and queries copied; filters validated 2026-12-11); 2026-12-12 (files answered); 2026-12-18 (file block in a body; emoji icon)
- Deciders: user
- Design sections: 7 (steps 2a, 2b, 3, 5, 6)
- Open questions: 2
- Supersedes: none (the 2026-12-07 refusal of files, collections and queries is superseded by the copy path below)

## Context

A move carries more than objects: files and media, collections (sets of objects), queries
(saved filters), and an icon on an object. Each has its own API shape.

## Decision

- **Files and media (step 3).** A file is downloaded from the source and uploaded to the
  target. The copy gets a new id. Verify compares the bytes, reading the copy back with
  the upload's id as the object id (confirmed live). The file path is `file_copy`.
- **File block in a body (step 2b).** A file, image, video, audio or PDF block points at a
  file object. The file is a dependency, like a body link, so the review lists it with
  Move or Drop. It cannot keep a Reference, since a block cannot point across spaces. A
  moved file is copied first, and the block is written with the copy's id, and the
  markdown link with it. A dropped file's block and its link line are left out. A kept
  file keeps its id. Bookmark blocks also point at an object and are not covered yet
  ([issue 86](https://github.com/Mikeprod/anyherd/issues/86)).
- **Icon (step 2a).** An emoji icon is copied: the read takes the top-level `icon`
  (`dto::emoji_icon_of`), and the copy sets it with `set_properties` on `icon_emoji` after
  the create. A named icon, an image icon and a colour are not copied yet. Collections,
  files, queries and templates do not get their icon copied.
- **Collections (step 5).** Each moved collection is created in the target with its
  `items` mapped through the id map. The API refuses item ids outside the target space, so
  a collection is created only after its members are copied. Verify compares members in
  order.
- **Queries (step 6).** A moved query is recreated from its stored filter. A query holds
  no object ids, so nothing is mapped, but the type and property keys must exist in the
  target (step 0). Verify compares the type and the filters. The filters over the `file`,
  `collection` and `query` type keys were validated (2026-12-11).

## Consequences

- A file copy is the only copy that re-uploads data; its verify reads bytes, not text.
- A collection whose member fails to copy is not created.

## Alternatives considered

- A native file move. Not offered by the API (question 2 answered by download and re-upload).

## Verification

- Live: `crates/move/tests/live_kinds.rs` (file, collection, query copies; passed serially
  on 2026-12-12), `live_files.rs` (passed 2026-12-12).
- Unit: `crates/move/src/file_copy/tests.rs`, `collection_copy` tests, `query_copy` tests.
