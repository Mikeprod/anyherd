# Agent workflow

The project agents live in `agents/<name>/`. Each folder is one agent: `agent.md` is its
prompt (its name, when to use it, the tools it gets, and its rules), and `CONTEXT.md` is its
contract (inputs, process, output and check). Ask for one by name, for example "run the
safety-rules-reviewer on this branch". The agent reports back in its final message.

Agents are advice. They do not commit, and the reviewers do not edit files.
`roadmap-challenger` writes its findings to its output folder and nothing else. The author
of the change decides what to act on.

## The agents

| Agent | Use it when | Reads | Changes files | Runs |
|---|---|---|---|---|
| `safety-rules-reviewer` | Once per pull request, after its last commit | the branch diff (`git diff main...HEAD`), `CLAUDE.md`, the design safety section | no | `git` read commands, `scripts/checks/check_architecture.py` |
| `api-notes-verifier` | Backend code or DTOs changed | `crates/backend/src`, `docs/API-REFERENCE.md`, `docs/API-NOTES.md` | no | `git` read commands |
| `user-docs-checker` | A feature is done and its tests pass | `docs/user/`, `README.md`, the code, `docs/ROADMAP.md` (Verification debt) | no | `git` read commands, `scripts/checks/check_links.py` |
| `cli-tui-parity-reviewer` | The filter, the planner, the CLI or a TUI move screen changed | filter, planner, `bin/anyherd`, the TUI review and copy screens | no | `git` read commands, `cargo test --workspace` |
| `docs-drift-keeper` | A module or live test file was added, moved or removed | the module maps (`docs/MODULES.md` and each crate's `MODULES.md`), `docs/LIVE-TESTS.md` | only those files | `python -I scripts/checks/check_modules_map.py` |
| `live-test-author` | A new live test is needed, or a live test must follow a changed flow | the live tests and the screens they drive | yes: live test files | `cargo test --workspace --no-run`, `cargo test --workspace` |
| `roadmap-challenger` | Before planning a release, or when a roadmap item is added or changed | `docs/ROADMAP.md`, the last entry of `docs/STATUS-LOG.md`, the design sections the open items cite, the GitHub state (dry run of `scripts/roadmap/roadmap_sync.py`, read-only `gh issue` commands) | only its output folder, `agents/roadmap-challenger/output/` | `python -I scripts/roadmap/roadmap_sync.py` (dry run), `gh issue` read commands |

What each agent refuses to do:

- No agent calls Anytype, reads `ANYHERD_API_KEY`, or runs a test with `--ignored`.
  Live tests run only when you ask, with the commands in `docs/LIVE-TESTS.md`.
- The reviewers never edit a file. `docs-drift-keeper` is the only agent that edits
  docs, and only the module maps and `docs/LIVE-TESTS.md`.
- `live-test-author` edits live tests and never runs them.

## The workflow

Run the agents at the steps below. The hard rules are in the root `CLAUDE.md`; the
conventions are in `docs/CONVENTIONS.md`.

1. **Start.** Cut the branch from `main` (docs/CONVENTIONS.md). Read the design
   sections for the change, and the `CLAUDE.md` of each crate it touches.
2. **Tests first.** Write the failing non-live tests. For a live test, use
   `live-test-author`.
3. **Implement.** If the change touches the filter, the planner, the CLI or the move
   screens, run `cli-tui-parity-reviewer` with the filter string or move selection that
   the change affects. If it touches `crates/backend`, run `api-notes-verifier`.
4. **Decisions.** If a decision changed, add a record in `docs/adr` (from `TEMPLATE.md`),
   update the design section it governs (in the crate's `DESIGN.md`, or in `docs/DESIGN.md`
   for a shared section), and set the status in `docs/ROADMAP.md`. Say so in the commit message.
5. **Structure.** If a module or live test file was added, moved or removed, run
   `docs-drift-keeper`.
6. **Checks.** Run `scripts/check.ps1` or `scripts/check.sh`. Fix every failure. `--list`
   shows the steps; `--only NAME` (PowerShell: `-Only NAME`) runs one step, and `--skip NAME`
   leaves one out. CI runs the checks that need no compiler on every pull request, with the
   same script.
7. **Docs.** When the feature is done and its tests pass, run `user-docs-checker`, then
   fix the user docs it reports.
8. **Pull request.** Run `safety-rules-reviewer` once, after the last commit, on the whole
   branch (`git diff main...HEAD`). Fix each violation, or say why it does not apply. It does
   not run per commit.
9. **Report.** Summarise what changed, what is unverified, and what the user needs to
   run.

Example prompts:

    Run the safety-rules-reviewer on this branch (git diff main...HEAD and the working tree).
    Run the api-notes-verifier on crates/backend.
    Run the cli-tui-parity-reviewer for the filter string "type:task -archived".

## Generated copies

Claude Code loads agents only from `.claude/agents/`. Each `agents/<name>/agent.md` is copied
there by `python -I scripts/agents/sync_agents.py`. Edit the folder, then run the script. Do not edit
the copy: `scripts/check.ps1` and `scripts/check.sh` fail when a copy is missing, stale or stray.

An agent that cites a root hard rule does it as `rule N "title"`, where the title is a phrase
from that rule, or as `hard rule N`. `scripts/checks/check_agent_rules.py` fails when a number does
not exist or a title is not in its rule. It also compares every hard rule with
`docs/hard-rules.lock.json`, which stores each rule's wording as a SHA-256. A rule that was
reworded fails the check and names the agents that cite it. After the prompts are checked, accept
the change with `python -I scripts/checks/check_agent_rules.py --update`, and review the lock diff
with the `CLAUDE.md` change. The check does not compare the rest of a prompt.

## Known gaps

- **Link check covers relative links only.** `scripts/checks/check_links.py` checks the links in
  every Markdown file of the repository, except the generated copies in `.claude/`. It does not
  fetch external URLs. It runs in `check.ps1` and `check.sh`, after the decision-record check.
  The rule is recorded in ADR-0034.
- **Agents cannot run live tests.** The live tests, and any check that needs Anytype, are
  run by you.
- **Reports are final messages.** The agents report in their final message. They do not
  call a separate reporting tool.
- **Verdicts follow the design text.** `cli-tui-parity-reviewer` marks a difference as
  intended only when `docs/DESIGN.md` says so. If the design and the code disagree, it
  reports both and stops.

## Retired agents

Four agents were removed in an earlier cleanup: `tui-refusal-tests-author`,
`live-bin-actions-author`, `live-review-decisions-author` and `live-skip-remover`. Their
work is in the code and tests. Their definitions are in the git history from before they were
removed, if you need the old prompts.
