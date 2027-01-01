# Module map: core

Part of the [module map](../../docs/MODULES.md). Rules for this crate are in [CLAUDE.md](CLAUDE.md).

## Pure core (`crates/core`)

No IO. Safe to test without a backend.

| Module | Purpose |
|---|---|
| `lib.rs` | Domain types: ids, spaces, objects, properties. |
| `filter.rs` | Filter language. Parses `key:value` terms and matches objects. |
| `filter/types.rs` | `Filter`, `Term`, `Key`, `Op`, `FilterError`. |
| `filter/parse.rs` | Turns the typed string into terms. |
| `filter/matching.rs` | Checks an object against a filter. |
| `plan.rs` | Move planner entry points: `plan`, `hold_out`. |
| `plan/types.rs` | `Node`, `Request`, `Decision`, `Via`, `Plan`. |
| `plan/graph.rs` | The graph of objects read so far. |
| `plan/walk.rs` | Walks dependencies and decides what each object does. |
| `schema.rs` | Type comparison for a move (step 0). |
| `schema/types.rs` | Property definitions and type shapes. |
| `schema/builtin.rs` | Maps a source built-in key (camel case) to the target's key. |
| `schema/check.rs` | Says whether a target type matches the source. |
| `schema/steps.rs` | The creations needed to make the target match. |
| `props.rs` | Property edits: pick a property, type a value. |
| `props/value.rs` | Value parsing. |
| `props/formats.rs` | Which formats a property accepts, and how they show. |
| `props/plan.rs` | Plans a property write. |
| `access.rs` | What a key may do in a space: `Permission` and `KeyAccess`. Pure. |
| `body_link.rs` | Body links: `link` blocks in a note's markdown. Placement of unseen links, and the public functions. |
| `body_link/markup.rs` | The `<link>` markup: marking, resolving, the plain text of a block, and the comparable body. Pure. |
| `body_link/notes.rs` | The notes after a link: mention, link block, Bin and gone. Pure. |
| `mention.rs` | Mentions: object references written in text. |
| `snippet.rs` | A short label for an object with no name, from its body. |
| `filter/tests/` | Filter parse, type-term and match tests. |
| `plan/tests/` | Planner tests: dependencies, decisions, policy. |
| `schema/tests/` | Type check and step tests. |
| `*/tests.rs` | Test roots: one per module that has tests. |
