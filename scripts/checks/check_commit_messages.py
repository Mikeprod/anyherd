"""Check that commit subjects follow Conventional Commits (docs/CONVENTIONS.md).

Usage:  python -I scripts/checks/check_commit_messages.py RANGE
        python -I scripts/checks/check_commit_messages.py --message-file PATH

RANGE is a git revision range, for example main..HEAD. A single revision, for example
HEAD, checks only that commit. Merge commits are skipped.

--message-file checks the subject in a commit message file, as the commit-msg hook
passes it (.githooks/commit-msg). Git's own "Merge ", "fixup! " and "squash! " subjects
are allowed there, because git writes them and they are rewritten before a merge; CI
still rejects the last two.

Checked: the type is one of the allowed types, the optional scope and "!" have the
right form, and the description is present and has no full stop.
Exit status is 0 when every commit conforms, 1 otherwise. Standard library only.
"""

import re
import subprocess
import sys
from pathlib import Path

TYPES = ("build", "chore", "ci", "docs", "feat", "fix", "perf", "refactor", "test")
GIT_OWN_SUBJECTS = ("Merge ", "fixup! ", "squash! ")
HEADER = re.compile(r"^(?P<type>[a-z]+)(\((?P<scope>[a-z0-9][a-z0-9_./-]*)\))?(?P<bang>!)?: (?P<desc>\S.*)$")


def problems(subject):
    """Return the reasons a subject does not conform; an empty list means it conforms."""
    match = HEADER.match(subject)
    if match is None:
        return ["expected type(scope): description"]
    found = []
    if match["type"] not in TYPES:
        found.append(f"type '{match['type']}' is not one of {', '.join(TYPES)}")
    if match["desc"].endswith("."):
        found.append("the description ends with a full stop")
    return found


def commits(spec):
    """Yield (sha, subject) for each non-merge commit in the range, or the one revision."""
    command = ["git", "log", "--no-merges", "--format=%H%x1f%s"]
    if ".." not in spec:
        command += ["-n", "1"]
    output = subprocess.run(
        command + [spec],
        capture_output=True,
        text=True,
        check=True,
    ).stdout
    for line in output.splitlines():
        sha, _, subject = line.partition("\x1f")
        yield sha, subject


def message_subject(path):
    """Return the first line of a commit message that is not a git comment."""
    with Path(path).open(encoding="utf-8") as handle:
        for line in handle:
            if not line.startswith("#") and line.strip():
                return line.rstrip("\r\n")
    return ""


def check_message_file(path):
    """Return the exit status for the hook: 0 when the subject conforms, 1 otherwise."""
    subject = message_subject(path)
    if subject.startswith(GIT_OWN_SUBJECTS):
        return 0
    found = problems(subject)
    if not found:
        return 0
    print(f"commit message {subject!r} is not Conventional Commits:", file=sys.stderr)
    for reason in found:
        print(f"  - {reason}", file=sys.stderr)
    print("Use type(scope): description, for example feat(core): add filter parser.", file=sys.stderr)
    print("See CONTRIBUTING.md, Commit messages.", file=sys.stderr)
    return 1


def check_range(spec):
    """Return the exit status for the commits in a range: 0 when all conform, 1 otherwise."""
    checked = 0
    bad = 0
    for sha, subject in commits(spec):
        checked += 1
        found = problems(subject)
        if found:
            bad += 1
            print(f"{sha[:7]} {subject!r}: {'; '.join(found)}", file=sys.stderr)
    if bad:
        print(
            f"{bad} of {checked} commits do not follow Conventional Commits (see docs/CONVENTIONS.md).",
            file=sys.stderr,
        )
        return 1
    print(f"{checked} commits follow Conventional Commits.")
    return 0


def main(argv):
    if len(argv) == 3 and argv[1] == "--message-file":
        return check_message_file(argv[2])
    if len(argv) != 2:
        print("usage: check_commit_messages.py RANGE | --message-file PATH", file=sys.stderr)
        return 2
    return check_range(argv[1])


if __name__ == "__main__":
    sys.exit(main(sys.argv))
