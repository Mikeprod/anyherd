"""Check that each CLAUDE.md exists and stays within its size limit.

The root CLAUDE.md holds the hard rules and must stay short. Each crate, and the
binary, has a short CLAUDE.md with its own rules. The limits are in this file, in
lines. A missing file is a problem too: every crate has one.

Exit status is 0 when every file is present and within its limit, 1 otherwise.
Read-only. Standard library only.

Run from anywhere:  python -I scripts/checks/check_claude_md_size.py
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # the shared scripts/repo_paths.py
from repo_paths import ROOT  # noqa: E402

ROOT_LIMIT = 80  # lines in the root CLAUDE.md
CRATE_LIMIT = 40  # lines in each crate's or the binary's CLAUDE.md
CRATES = ["core", "backend", "move", "cli", "tui"]


def expected_files():
    """Return (repo-relative path, line limit) for every CLAUDE.md that must exist."""
    files = [("CLAUDE.md", ROOT_LIMIT)]
    files += [(f"crates/{name}/CLAUDE.md", CRATE_LIMIT) for name in CRATES]
    files.append(("bin/anyherd/CLAUDE.md", CRATE_LIMIT))
    return files


def line_count(text):
    return len(text.splitlines())


def problems(root):
    found = []
    for rel, limit in expected_files():
        path = Path(root) / rel
        if not path.exists():
            found.append(f"{rel} is missing")
            continue
        count = line_count(path.read_text(encoding="utf-8"))
        if count > limit:
            found.append(f"{rel} has {count} lines; the limit is {limit}")
    return found


def main(root=ROOT):
    found = problems(root)
    if found:
        print(f"CLAUDE.md size check: {len(found)} problem(s):")
        for problem in found:
            print(f"  {problem}")
        return 1
    print("CLAUDE.md size check: every file is present and within its limit.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
