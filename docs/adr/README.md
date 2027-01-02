# Architecture decision records

Each decision that changes how Anyherd behaves, is built, or is checked has one
record here. `docs/DESIGN.md` describes the current design and links to these
records. `docs/ROADMAP.md` tracks the work and its status.

## Rules

- Copy `TEMPLATE.md` to `NNNN-short-slug.md`, using the next free number. Numbers
  are never reused.
- A decision that changes an accepted one gets a new record. Set the old record's
  status to `Superseded by ADR-NNNN` and link the new one. Do not rewrite history
  in place; the `History` section records dated changes to a rule.
- Status is one of `Proposed`, `Accepted`, `Deprecated`, or `Superseded by ADR-NNNN`.
- Record the decision, not the status of its build. Build status goes in
  `docs/ROADMAP.md`.
- Add the record to the index below in the same change.
- "Design sections" names sections that exist in `docs/DESIGN.md`, and the index repeats
  them. "Milestones" links to the items of the milestone table in `docs/ROADMAP.md`, and that
  table names the same records. "Open questions" names the question issues (label `question`) the record answers.
  Leave out a line that has nothing to name.
- `python -I scripts/check_adr.py` checks the file names, the required fields, the
  status values and this index. `scripts/check.ps1` runs it.

Decisions made before this folder existed are in the git history of
`docs/DESIGN.md` (for example `git log -p -- docs/DESIGN.md`). The records here
were split out of that file on 2026-12-19.

## Index

| ADR | Title | Status | Design sections |
|---|---|---|---|
| [0001](0001-workspace-and-layering.md) | Workspace layout and dependency direction | Accepted | 2 |
| [0002](0002-http-backend-and-backend-trait.md) | The HTTP API is the only backend; the Backend trait | Accepted | 2 |
| [0003](0003-approved-dependencies.md) | Approved dependencies | Accepted | 2 |
| [0004](0004-elm-style-state-loop.md) | Elm-style state and update loop | Accepted | 6 |
| [0005](0005-filter-language.md) | Filter language | Accepted | 4, 5 |
| [0006](0006-command-line-move.md) | Command-line move | Accepted | 5, 8 |
| [0007](0007-bin.md) | The Bin: scope, moves, restore and permanent delete | Accepted | 5 |
| [0008](0008-move-planning-and-review.md) | Move planning and review | Accepted | 7 |
| [0009](0009-reference-rules.md) | Where a Reference is allowed | Accepted | 7 |
| [0010](0010-type-and-property-creation.md) | Creating types and properties in the target | Accepted | 7 |
| [0011](0011-object-copies.md) | Object copies: new ids, block bodies, reuse and duplicates | Accepted | 7 |
| [0012](0012-links-and-mentions-in-copies.md) | Links and mentions in copies | Accepted | 3, 7 |
| [0013](0013-files-icons-collections-queries.md) | Files, icons, collections and queries | Accepted | 7 |
| [0014](0014-template-dependencies.md) | Templates reached as dependencies, and their defaults | Accepted | 3, 7 |
| [0015](0015-template-reuse-and-differences.md) | Template reuse, duplicates and differences | Accepted | 7 |
| [0016](0016-move-log-and-recovery.md) | Move log and recovery of unfinished copies | Accepted | 7 |
| [0017](0017-backups.md) | Backups before moves and permanent deletes | Accepted | 8 |
| [0018](0018-verify.md) | Verify before any source is archived | Accepted | 7, 8 |
| [0019](0019-source-deletion-and-failure.md) | Source deletion as the move action; failure handling | Accepted | 5, 7, 8 |
| [0020](0020-safety-rules.md) | Safety rules for bulk actions | Accepted | 7, 8 |
| [0021](0021-configuration-and-profiles.md) | Configuration and profiles | Accepted | 5, 8, 9 |
| [0022](0022-testing-without-ci.md) | Testing, and no CI before v1 | Accepted | 1, 10 |
| [0023](0023-v1-scope-and-api-version.md) | V1 scope, and the v2 API | Accepted | 1, 9 |
| [0024](0024-errors-and-notices.md) | Errors, notices and names in messages | Accepted | 2 |
| [0025](0025-labels-for-nameless-objects.md) | Labels for objects without a name | Accepted | 3, 5 |
| [0026](0026-preview-and-other-space-lookup.md) | Preview timing and the lookup in other spaces | Accepted | 5 |
| [0027](0027-keys-status-bar-and-quit.md) | Key scope, status bar and quit | Accepted | 5 |
| [0028](0028-bulk-property-edit.md) | Bulk property edit | Accepted | 5 |
| [0029](0029-ctrl-q-in-modal-screens.md) | Ctrl+Q inside modal screens does not quit | Accepted | 5 |
| [0030](0030-copy-screen-confirm-names-the-action.md) | The copy screen confirm names the action | Accepted | 5, 7, 8 |
| [0031](0031-names-from-a-lookup-in-copy-errors.md) | Copy and move errors name objects from a lookup | Accepted | 2, 7 |
| [0032](0032-status-bar-on-a-narrow-window.md) | The status bar keeps the object count on a narrow window | Accepted | 5 |
| [0033](0033-ci-before-the-v1-release.md) | CI and the release workflows merge before the v1 release | Accepted | 1, 10 |
| [0034](0034-user-doc-link-check.md) | A link and anchor check for the user docs | Accepted | 10 |
| [0035](0035-cli-does-not-depend-on-tui.md) | The CLI does not depend on the TUI | Accepted | 2, 5 |
| [0036](0036-one-clippy-step.md) | One clippy step covers all targets | Accepted | 10 |
| [0037](0037-confirmed-duplicates-are-copied.md) | A confirmed duplicate is always copied | Accepted | 7 |
| [0038](0038-scratch-spaces-found-by-name.md) | Live-test scratch spaces are found by name, and one probe checks Anytype first | Accepted | 10 |
| [0039](0039-release-pipeline.md) | Release pipeline: crates.io, docs site, nightly and audit | Accepted | 1, 10 |
| [0040](0040-rename-to-anyherd.md) | The project is named anyherd, with no migration code | Accepted | 1, 2, 9 |
| [0041](0041-scratch-space-names-anyherd.md) | The default scratch space names are anyherd-test-source and anyherd-test-target | Accepted | 10 |
| [0042](0042-nightly-tags-per-build.md) | Each nightly is published under its own tag | Accepted | 10 |
| [0043](0043-release-profile.md) | Release binaries are stripped and built with thin LTO | Accepted | 10 |
| [0044](0044-backup-commands-json-output.md) | Backup commands print JSON with `--json` | Accepted | 5 |
| [0045](0045-per-crate-claude-and-design.md) | Each crate has its own CLAUDE.md, design part and module map | Accepted | 2, 3, 4, 5, 6, 7 |
| [0046](0046-repo-checks-on-every-pull-request.md) | The repo checks run on every pull request, and can run in part | Accepted | 10 |
| [0047](0047-hard-rules-lock.md) | The hard rules are locked, and a change to one is an explicit update | Accepted | 10 |
| [0048](0048-script-and-workflow-linters.md) | Linters for the scripts and the workflow files | Accepted | 10 |
| [0049](0049-trusted-publishing-crates-io.md) | Publish the crates with trusted publishing | Accepted | 10 |
| [0050](0050-settings-format-and-migration.md) | Settings format version, defaults and migration | Accepted | 9 |
| [0051](0051-key-management.md) | Key management: what is stored per profile, and how it is kept current | Proposed | 5, 9 |
| [0052](0052-permission-probe.md) | Anyherd asks for each key's permission and the user's role, and refuses writes they do not allow | Proposed | 5, 9 |
