# CLAUDE.md: anyherd

Terminal UI and command line for Anytype: browse, filter, select, bulk-edit, and move objects between spaces with their dependencies.

## Read first

- `docs/DESIGN.md` is the design. Each crate's part is in `crates/<name>/DESIGN.md`. Each decision is a record in `docs/adr/` (index: `docs/adr/README.md`). The status of each milestone is in `docs/ROADMAP.md`. Read the design and the records for an area before any change.
- Each crate has a short `CLAUDE.md` with its own rules. Read the one for the crate you change. Its modules are listed in `crates/<name>/MODULES.md`; `docs/MODULES.md` is the overview.
- Conventions, commands and documentation rules: `docs/CONVENTIONS.md`. Workflow and agents: `docs/AGENT-WORKFLOW.md`. Setup: `docs/DEVELOPMENT.md`.
- Items marked **[verify]** in the design are unconfirmed. Do not implement against them until `docs/API-NOTES.md` records the answer.
- If the design and the code disagree, stop and ask which is right. Do not silently pick one.

## Hard rules

1. **Never touch a real space in tests or during development.** Integration tests may only use the space named in `ANYHERD_TEST_SPACE`. If that variable is unset, skip the test.
2. **Never delete source objects without a passing verify** in the same run. The executor must check this in code, not only in the UI.
3. **Dry run is the default** for every bulk action. Do not add a path that skips the plan.
4. **No IO in `core` or in `update`/`render`.** The planner, filter parser and TUI state logic must stay pure so they can be tested without a backend.
5. **Never log secrets.** The API key is read from env or a key file and must be redacted in `tracing` output.
6. **Do not invent API endpoints or fields.** Use only endpoints listed in `docs/API-REFERENCE.md`, with the live evidence in `docs/API-NOTES.md`. If it is missing, add a spike task instead of guessing.
7. **Do not add dependencies** that are not on the approved list in `docs/adr/0003-approved-dependencies.md` without asking first. Adding one means changing that record.
8. **Ask before changing a default that affects data safety**, such as what the planner does with an undecided dependency or how backups behave. The records are ADR-0008 and ADR-0017. Other safety rules are settled by the records.
9. **Record the Anytype app version.** The Anytype app version is part of every live-test and API fact. Record the version the app reported (its file version, `Anytype.exe` under `%LOCALAPPDATA%\Programs\anytype` in Windows, and the app's start time) with each live run and each rate-limit or API finding. An investigation of the API limits runs against one pinned version: write the pinned version at the top of the record, and do not compare numbers across versions without saying so. A finding without a version is not confirmed for the current app.
