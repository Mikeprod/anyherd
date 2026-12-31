"""Print the CHANGELOG.md section for one version, for use as release notes.

Usage:  python -I scripts/release/changelog_notes.py 0.2.0

The section starts at the heading "## [0.2.0] ..." and ends before the next "## " heading.
Exit status is 0 when the section exists and is not empty, 1 otherwise (message on stderr).
Standard library only.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # the shared scripts/repo_paths.py
from repo_paths import ROOT  # noqa: E402

CHANGELOG = ROOT / "CHANGELOG.md"
HEADING = re.compile(r"^## \[([^\]]+)\]")


def section_for(text, version):
    """Return the stripped body under '## [version]', or None if there is no such heading."""
    lines = text.splitlines()
    start = None
    for index, line in enumerate(lines):
        match = HEADING.match(line)
        if match is None:
            continue
        if start is not None:
            return "\n".join(lines[start:index]).strip()
        if match.group(1) == version:
            start = index + 1
    if start is None:
        return None
    return "\n".join(lines[start:]).strip()


def main(argv):
    if len(argv) != 2:
        print("usage: changelog_notes.py VERSION", file=sys.stderr)
        return 2
    version = argv[1]
    body = section_for(CHANGELOG.read_text(encoding="utf-8"), version)
    if body is None:
        print(f"CHANGELOG.md has no section for [{version}]", file=sys.stderr)
        return 1
    if not body:
        print(f"CHANGELOG.md section [{version}] is empty", file=sys.stderr)
        return 1
    print(body)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
