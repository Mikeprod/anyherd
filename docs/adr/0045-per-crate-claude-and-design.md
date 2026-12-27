# ADR-0045: Each crate has its own CLAUDE.md, design part and module map

- Status: Accepted
- Date: 2026-12-26
- Deciders: user
- Design sections: 2, 3, 4, 5, 6, 7
- Supersedes: none

## Context

The root `CLAUDE.md` had grown to about 106 lines, with the hard rules, the commands,
the conventions, the milestone workflow and the logs instructions in one file. Every session
loaded all of it, whatever it was about to change. `docs/DESIGN.md` (366 lines) and
`docs/MODULES.md` (284 lines) held every crate in one file, so a change to one crate meant
reading all of them.

## Decision

- The root `CLAUDE.md` holds the hard rules, the pointers to the other files, and the rule
  that the pinned Anytype version is recorded. The commands, conventions and documentation
  rules are in `docs/CONVENTIONS.md`. The milestone workflow and the agents are in
  `docs/AGENT-WORKFLOW.md`.
- Each crate and `bin/anyherd` has a short `CLAUDE.md` with its own rules. Each crate's
  `CLAUDE.md` names the design and module files of that crate.
- `docs/DESIGN.md` keeps the numbered sections, so references such as "section 7, step 2"
  stay valid. Sections 1, 2, 8, 9 and 10 stay in it. Sections 3 to 7 move, one crate each, to
  `crates/<name>/DESIGN.md`, and keep their headings in `docs/DESIGN.md` with a link. A
  section number never changes.
- `docs/MODULES.md` keeps the crate layout, the "where to start" table and the finding notes.
  Each crate's module tables are in `crates/<name>/MODULES.md`, and in `bin/anyherd/MODULES.md`
  for the binary. `scripts/checks/check_modules_map.py` reads all of them.
- `scripts/checks/check_claude_md_size.py` checks that every `CLAUDE.md` exists and is within
  its limit. The limits are written in the script: 80 lines for the root, 40 for each crate
  and the binary.
- The safety reviewer runs once per pull request, after its last commit. It does not run per
  commit.

## Consequences

- A change to one crate reads that crate's `CLAUDE.md`, `DESIGN.md` and `MODULES.md`, and
  the hard rules.
- A new crate needs its own `CLAUDE.md`, `DESIGN.md` and `MODULES.md`. The size check fails
  when `CLAUDE.md` is missing; the module-map check fails when a source file is not named.
- Design text moved out of `docs/DESIGN.md`. A reader looking for a crate's design opens the
  crate's file, and the stub in `docs/DESIGN.md` says where it is.
- The crate folders now hold three markdown files each. They ship in the crates.io packages
  unless excluded.

## Alternatives considered

- Keep one design file and split only the module map. Rejected by the user for the design:
  each crate's design is what a change reads.
- Renumber the design sections per crate. Rejected: the numbers are cited in code, in the
  records and in the milestones, and the design says they stay stable.
- Keep the root `CLAUDE.md` whole and add crate files beside it. Rejected: the root file is
  the one loaded every session, and it was the part to cut.

## Verification

- `scripts/tests/test_check_claude_md_size.py` and `scripts/tests/test_check_modules_map.py`
  test the two checks. Both run in `scripts/check.ps1` and `scripts/check.sh`.
- `scripts/checks/check_adr.py` checks that each section number cited by this record exists in
  `docs/DESIGN.md`.
- The safety reviewer and the docs-drift keeper read the new file names (see
  `docs/AGENT-WORKFLOW.md`).
- `scripts/check.sh` passes on this change, including the Rust tests, clippy and fmt.

## History

- 2026-12-26: Accepted with the first split (issue 30).
