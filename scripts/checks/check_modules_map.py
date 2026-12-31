"""Check the module maps for drift against the Rust sources.

The map is docs/MODULES.md, which lists the crates and where to start, plus one
MODULES.md in each crate folder and in bin/anyherd, which list that crate's files.

Three checks, nothing else:

1. Existence. Every backticked path in the maps must match something real.
   A `.rs` path must match a source file; a path ending in `/` must be a
   directory; a `*` is a wildcard that must match at least one file.

2. Coverage. Every `.rs` file under crates/ and bin/ must be named in a map,
   either by a file path anywhere in the maps, or by a file, directory or
   wildcard in the first cell of a table row.

3. Uniqueness. A map file must not name the same path in the first cell of two
   table rows. Merge the rows, and keep each path's description in one row.

Paths are resolved against the crate section they appear in. Under
`## TUI (crates/tui)` the name `update/keys.rs` means `crates/tui/src/update/keys.rs`.
Sections with no crate (such as "Where to start") need full repo paths. Each map
file is read on its own, so a crate section never leaks into the next file.

Exit status is 0 when both hold, 1 otherwise. Read-only. Standard library only.

Run from anywhere:  python -I scripts/checks/check_modules_map.py
"""

import fnmatch
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # the shared scripts/repo_paths.py
from repo_paths import ROOT  # noqa: E402

MAP = ROOT / "docs" / "MODULES.md"
SOURCE_DIRS = ["crates", "bin"]
SKIP_DIRS = frozenset(("target", ".git"))
HEADING = re.compile(r"^##\s.*?`((?:crates|bin)/[^`]+)`")
TOKEN = re.compile(r"`([^`\s]+\.rs|[^`\s]+/|[^`\s]*\*[^`\s]*)`")
FIRST_CELL = re.compile(r"^\|\s*`([^`\s]+)`")
EXTRA_DIRS = ["crates/tui/src/render/tests/snapshots"]  # holds no .rs files


def below(base):
    """Every path under base, except those inside a folder named in SKIP_DIRS."""
    for path in base.rglob("*"):
        if not set(path.relative_to(base).parts) & SKIP_DIRS:
            yield path


def source_files():
    found = []
    for top in SOURCE_DIRS:
        for path in below(ROOT / top):
            if path.name.endswith(".rs") and path.is_file():
                found.append(path.relative_to(ROOT).as_posix())
    return sorted(found)


def directories():
    found = set(EXTRA_DIRS)
    for top in SOURCE_DIRS:
        base = ROOT / top
        for path in [base, *below(base)]:
            if path.is_dir():
                found.add(path.relative_to(ROOT).as_posix())
    return found


def section_base(crate_path):
    """`crates/tui` -> `crates/tui/src`; `bin/anyherd` -> `bin/anyherd/src`."""
    return crate_path + "/src"


def resolve(token, base):
    if base is None or token.startswith(("crates/", "bin/")):
        return token
    return base + "/" + token


def extract(text):
    """Return (every resolved path token, resolved first-cell tokens)."""
    tokens, first_cells = [], []
    base = None
    for line in text.split("\n"):
        heading = HEADING.match(line)
        if heading:
            base = section_base(heading.group(1))
            continue
        if line.startswith("## "):
            base = None
            continue
        if line.startswith("```"):
            continue
        for match in TOKEN.findall(line):
            if "<" not in match:
                tokens.append(resolve(match, base))
        cell = FIRST_CELL.match(line)
        if cell and "<" not in cell.group(1):
            first_cells.append(resolve(cell.group(1), base))
    return tokens, first_cells


def path_matches(token, path):
    """True if a map path (already resolved) names this repo-relative file."""
    if "*" in token:
        return fnmatch.fnmatch(path, token) or fnmatch.fnmatch(path, "*/" + token)
    return path == token or path.endswith("/" + token)


def dir_matches(token, dirs):
    name = token.rstrip("/")
    return any(d == name or d.endswith("/" + name) for d in dirs)


def covers(token, path):
    """True if a first-cell token covers this file (by path or as a directory)."""
    if token.endswith("/"):
        return ("/" + token.rstrip("/") + "/") in ("/" + path)
    return path_matches(token, path)


def repeated(cells):
    """The cells that occur more than once, each listed once, in first-seen order."""
    seen, repeats = set(), []
    for cell in cells:
        if cell in seen and cell not in repeats:
            repeats.append(cell)
        seen.add(cell)
    return repeats


def repeated_rows():
    """(map file, path) for each path that one map file lists in two table rows."""
    found = []
    for path in map_files():
        _, cells = extract(path.read_text(encoding="utf-8"))
        name = path.relative_to(ROOT).as_posix()
        found += [(name, cell) for cell in repeated(cells)]
    return found


def map_files():
    """docs/MODULES.md first, then the MODULES.md of each crate and of bin/anyherd."""
    crate_maps = sorted((ROOT / "crates").glob("*/MODULES.md"))
    bin_maps = sorted((ROOT / "bin").glob("*/MODULES.md"))
    return [MAP] + crate_maps + bin_maps


def read_maps():
    """Return (every resolved path token, resolved first-cell tokens) over all map files."""
    tokens, first_cells = [], []
    for path in map_files():
        file_tokens, file_cells = extract(path.read_text(encoding="utf-8"))
        tokens += file_tokens
        first_cells += file_cells
    return tokens, first_cells


def main():
    files = source_files()
    dirs = directories()
    tokens, first_cells = read_maps()
    problems = []

    # 1. Existence.
    for token in sorted(set(tokens)):
        if token.endswith("/"):
            if not dir_matches(token, dirs) and token not in dirs:
                problems.append(f"map names directory `{token}` which does not exist")
        elif "*" in token:
            if not any(path_matches(token, f) for f in files):
                problems.append(f"map names `{token}` but no source file matches")
        elif not any(path_matches(token, f) for f in files):
            problems.append(f"map names `{token}` but no source file matches")

    # 2. Coverage.
    plain = [t for t in tokens if "*" not in t and not t.endswith("/")]
    for path in files:
        named = any(path_matches(t, path) for t in plain) or any(covers(t, path) for t in first_cells)
        if not named:
            problems.append(f"not in the map: {path}")

    # 3. Uniqueness.
    for map_name, token in repeated_rows():
        problems.append(f"{map_name} lists `{token}` in more than one table row; merge the rows")

    if problems:
        print(f"module maps have drift ({len(problems)} problem(s)):")
        for problem in problems:
            print("  " + problem)
        return 1
    print(f"module maps match {len(files)} source files.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
