# ADR-0034: A link and anchor check for the user docs

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 10
- Supersedes: none

## Context

`CLAUDE.md` (Documentation) asks for a link and anchor check on the user docs before a
doc change is reported as done. No script existed, so the check was done by hand. That
is slow, and it is not repeatable. On 2026-12-20 the user asked for the missing script
and for it to join the local checks.

## Decision

- `scripts/check_links.py` is the link and anchor check. It uses the Python standard
  library only, like the other checks in `scripts/`.
- By default it checks `README.md` and every `.md` file under `docs/user/`. It takes files
  or directories as arguments to check others.
- For each relative link (inline, reference definition, or an `href` or `src` in HTML):
  - the file part must name an existing file or directory; a leading `/` is taken from the
    repository root;
  - when the target is a Markdown file, the `#anchor` must match a heading in that file,
    using GitHub's slug rules, with `-1`, `-2` and so on for repeated headings, or an
    `<a id>` or `<a name>` anchor.
- Links with a scheme (`https:`, `mailto:` and so on) are counted and not fetched.
- Code blocks and inline code are not scanned for links.
- The check is read-only. It exits 1 on any problem and prints each one with its file and line.
- `scripts/check.ps1` and `scripts/check.sh` run it after the decision-record check, so a
  broken link fails the local checks.

## Consequences

- A broken relative link or a missing heading in the user docs fails the local checks.
- External URLs are not checked, so a dead external link still passes. Checking them would
  need the network, and a third-party site being down would fail the local checks.
- Only the user docs are checked by default. The design, the records and the agent files
  are not user docs and are not scanned unless named.
- The slug rules follow GitHub's rendering. If the renderer changes its rules, the script
  must follow.
- The script has no automated test in the repository yet. Its cases were run by hand (see
  Verification). A follow-up can add them as a test.
- `docs/AGENT-WORKFLOW.md` and the `user-docs-checker` agent run this script and report its output.

## Alternatives considered

- Check links by hand, as the `user-docs-checker` agent did before. Rejected: it cannot be
  repeated exactly, and it is slow.
- An existing link checker, such as lychee or markdown-link-check. Rejected: lychee is a
  Rust dependency that is not on the approved list (ADR-0003), and markdown-link-check
  needs Node. A standard-library script matches the other checks.
- Check external URLs as well. Rejected for the reasons under Consequences.

## Verification

- The user docs pass: 52 relative links in 11 files (commit `33855f1`, 2026-12-20).
- Run by hand on a scratch fixture with deliberate breaks (a missing file, a bad anchor, a
  self-anchor, an HTML `href`, a reference definition, a missing directory argument). Each
  was reported with its file and line, and the good cases passed: repeated-heading anchors,
  `<a id>` anchors, angle-bracket targets, directory links, and links inside code.
- Not yet run: `scripts/check.ps1` and `scripts/check.sh` end to end. The shell script's
  syntax was checked, and the Python file compiles. The full runs include the cargo tests,
  so they have not been run for this change.

## History

- 2026-12-20: recorded.
