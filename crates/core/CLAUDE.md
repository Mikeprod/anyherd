# anyherd-core

The pure part: domain types, the filter language and the move planner. Design: [DESIGN.md](DESIGN.md) (sections 3, 3a and 4). Modules: [MODULES.md](MODULES.md).

## Rules

- No IO, no async, no UI or config crates (root hard rule 4). `check_architecture.py` enforces the crate list.
- Depends on no workspace crate.
- The planner reads only the `Node` it is given, so link storage changes stay local (ADR-0012).
- The filter parser and the planner are tested without a backend: table tests and in-memory graphs. Write the failing test first.
- A new filter key or planner decision needs a record in `docs/adr` and a change to `DESIGN.md` here.

## Commands

```bash
cargo test -p anyherd-core
```
