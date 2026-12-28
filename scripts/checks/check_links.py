"""Check that the relative links in the user docs resolve.

Checked by default: every .md file in the repository, except those under target/ and
.git/ and the generated copies in .claude/. Pass files or directories to check a subset.
For every Markdown link (inline, reference definition, or an href/src attribute in HTML) that is relative:

1. The file part must name an existing file or directory. A leading `/` is
   taken from the repository root.
2. The `#anchor` part, when the target is a Markdown file, must match a heading
   in that file (GitHub slug rules, with -1, -2 for repeated headings) or an
   `<a id=...>` / `<a name=...>` anchor.

Links with a scheme (https:, mailto:, and so on) are counted and not fetched.
Code blocks and inline code are not scanned for links.

Exit status is 0 when every relative link resolves, 1 otherwise. Read-only.
Standard library only.

Run from anywhere:  python -I scripts/checks/check_links.py [PATH ...]
"""

import os
import re
import sys
from urllib.parse import unquote

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
DEFAULT_TARGETS = [
    "README.md",
    "CLAUDE.md",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "docs",
    "crates",
    "bin",
    "agents",
    "scripts",
]
SKIP_DIRS = ("target", ".git")

FENCE = re.compile(r"^\s*(```|~~~)")
INLINE_CODE = re.compile(r"`[^`]*`")
LINK = re.compile(r"!?\[[^\]]*\]\(\s*<?([^)\s>]*)>?(?:\s+\"[^\"]*\")?\s*\)")
REFERENCE_DEF = re.compile(r"^\s{0,3}\[[^\]]+\]:\s*<?(\S+?)>?(?:\s.*)?$")
HTML_TARGET = re.compile(r"""\b(?:href|src)\s*=\s*["']([^"']+)["']""")
HEADING = re.compile(r"^\s{0,3}#{1,6}\s+(.*?)\s*#*\s*$")
HTML_ANCHOR = re.compile(r"""<a\s[^>]*?(?:id|name)\s*=\s*["']([^"']+)["']""", re.IGNORECASE)
SCHEME = re.compile(r"^[a-zA-Z][a-zA-Z0-9+.-]*:")


def rel(path):
    """Repository-relative path for messages; the full path when outside the repository."""
    try:
        name = os.path.relpath(path, ROOT)
    except ValueError:
        name = path
    if name.startswith(".."):
        name = path
    return name.replace(os.sep, "/")


def lines_outside_fences(text):
    """Yield (line number, raw line) for lines that are not inside a fenced block."""
    in_fence = False
    for number, line in enumerate(text.splitlines(), start=1):
        if FENCE.match(line):
            in_fence = not in_fence
            continue
        if not in_fence:
            yield number, line


def link_targets(line):
    """Return the link targets on one line, with inline code removed first."""
    prose = INLINE_CODE.sub("", line)
    targets = [m.group(1) for m in LINK.finditer(prose)]
    targets += [m.group(1) for m in HTML_TARGET.finditer(prose)]
    definition = REFERENCE_DEF.match(prose)
    if definition:
        targets.append(definition.group(1))
    return targets


def heading_plain_text(raw):
    text = re.sub(r"`([^`]*)`", r"\1", raw)
    return re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", text)


def slugify(raw_heading):
    text = heading_plain_text(raw_heading).strip().lower()
    text = re.sub(r"[^\w\- ]", "", text)
    return text.replace(" ", "-")


def anchors_of(text):
    """Return every anchor a reader can link to in a Markdown file, lower-cased."""
    anchors, seen = set(), {}
    for _, line in lines_outside_fences(text):
        heading = HEADING.match(line)
        if heading:
            slug = slugify(heading.group(1))
            count = seen.get(slug, 0)
            anchors.add(slug if count == 0 else f"{slug}-{count}")
            seen[slug] = count + 1
        anchors.update(m.group(1).lower() for m in HTML_ANCHOR.finditer(line))
    return anchors


def anchors_cached(path, cache):
    if path not in cache:
        with open(path, encoding="utf-8") as handle:
            cache[path] = anchors_of(handle.read())
    return cache[path]


def resolve_file_part(source, file_part):
    if file_part.startswith("/"):
        return os.path.normpath(os.path.join(ROOT, file_part.lstrip("/")))
    return os.path.normpath(os.path.join(os.path.dirname(source), file_part))


def check_target(source, target, cache):
    """Return a problem message for one relative target, or None when it resolves."""
    file_part, _, anchor = target.partition("#")
    anchor = unquote(anchor).lower()
    if not file_part:
        target_file = source
    else:
        target_file = resolve_file_part(source, unquote(file_part))
        if not os.path.exists(target_file):
            return f"link to '{file_part}', which does not exist"
        if os.path.isdir(target_file):
            return None
    if anchor and target_file.endswith(".md") and anchor not in anchors_cached(target_file, cache):
        return f"no heading '#{anchor}' in {rel(target_file)}"
    return None


def check_file(path, cache, problems, counts):
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    for number, line in lines_outside_fences(text):
        for target in link_targets(line):
            if not target or SCHEME.match(target):
                counts["external"] += 1
                continue
            counts["relative"] += 1
            problem = check_target(path, target, cache)
            if problem:
                problems.append(f"{rel(path)}:{number}: {problem}")


def markdown_files(targets, problems):
    found = []
    for target in targets:
        full = target if os.path.isabs(target) else os.path.join(ROOT, target)
        if os.path.isfile(full):
            found.append(full)
        elif os.path.isdir(full):
            for dirpath, dirnames, filenames in os.walk(full):
                dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
                found.extend(os.path.join(dirpath, n) for n in sorted(filenames) if n.endswith(".md"))
        else:
            problems.append(f"{target}: no such file or directory")
    return found


def main(argv):
    problems = []
    files = markdown_files(argv or DEFAULT_TARGETS, problems)
    counts = {"relative": 0, "external": 0}
    cache = {}
    for path in files:
        check_file(path, cache, problems, counts)

    if problems:
        print(f"check_links: {len(problems)} problem(s):")
        for problem in problems:
            print("  " + problem)
        return 1
    print(
        f"check_links: {counts['relative']} relative links in {len(files)} files resolve "
        f"({counts['external']} external links not fetched)."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
