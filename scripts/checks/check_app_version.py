"""Check that live findings record the Anytype app version (CLAUDE.md, "pinned version").

1. CLAUDE.md states the rule ("pinned version").
2. docs/LIVE-TESTS.md asks for the version of each run ("Anytype.exe").
3. In docs/API-NOTES.md, every section whose heading has a date on or after CUTOFF, and
   every bullet that says "live" and has such a date, names the app version: the word
   "app" or "Anytype.exe", followed by a version number.

Items dated before CUTOFF are not checked: the rule started on that date, and older
records state "not recorded" where the version is unknown.
"""

import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # the shared scripts/repo_paths.py
from repo_paths import ROOT  # noqa: E402

CUTOFF = "2026-12-24"
DATE = re.compile(r"\d{4}-\d{2}-\d{2}")
VERSION_NOTE = re.compile(r"(?i)\bapp\b.{0,80}?\d+\.\d+|Anytype\.exe.{0,80}?\d+\.\d+")
RULE_TEXT = "pinned version"
RUN_NOTE_TEXT = "Anytype.exe"


def dated_on_or_after_cutoff(text):
    """True when the first date in the text is on or after CUTOFF (ISO dates compare as text)."""
    match = DATE.search(text)
    return bool(match) and match.group(0) >= CUTOFF


def names_version(text):
    """True when the text names the app version next to the word app or Anytype.exe."""
    return bool(VERSION_NOTE.search(" ".join(text.split())))


def bullets(lines):
    """Yield (line number, joined text) for each top-level bullet in a section's lines."""
    start, parts = None, []
    for number, line in lines:
        if line.startswith("- "):
            if parts:
                yield start, " ".join(parts)
            start, parts = number, [line]
        elif line.startswith(" ") and parts:
            parts.append(line)
        else:
            if parts:
                yield start, " ".join(parts)
            start, parts = None, []
    if parts:
        yield start, " ".join(parts)


def sections(lines):
    """Yield (heading, numbered body lines) for each level-2 section of a Markdown file."""
    heading, body = None, []
    for number, line in enumerate(lines, start=1):
        if line.startswith("## "):
            if heading is not None:
                yield heading, body
            heading, body = (line[3:].strip(), number), []
        elif heading is not None:
            body.append((number, line))
    if heading is not None:
        yield heading, body


def notes_problems(text):
    """Problems in the API notes: undated-version live items from CUTOFF on."""
    problems = []
    lines = text.splitlines()
    for (title, heading_line), body in sections(lines):
        if dated_on_or_after_cutoff(title) and not names_version(" ".join(line for _, line in body)):
            problems.append(f"line {heading_line}: section '{title}' has no app version")
        for number, bullet in bullets(body):
            if "live" in bullet.lower() and dated_on_or_after_cutoff(bullet) and not names_version(bullet):
                problems.append(f"line {number}: live item has no app version")
    return problems


def rule_problems(root):
    """Problems with the rule text in CLAUDE.md and the run note in docs/LIVE-TESTS.md."""
    problems = []
    claude = (root / "CLAUDE.md").read_text(encoding="utf-8")
    if RULE_TEXT not in claude:
        problems.append("CLAUDE.md does not state the pinned-version rule")
    live_tests = (root / "docs" / "LIVE-TESTS.md").read_text(encoding="utf-8")
    if RUN_NOTE_TEXT not in live_tests:
        problems.append("docs/LIVE-TESTS.md does not ask for the app version of each run")
    return problems


def main(root=ROOT):
    problems = rule_problems(root)
    notes = (root / "docs" / "API-NOTES.md").read_text(encoding="utf-8")
    problems += notes_problems(notes)
    if problems:
        for problem in problems:
            print(f"check_app_version: {problem}", file=sys.stderr)
        return 1
    print(f"check_app_version: live findings from {CUTOFF} name the app version.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
