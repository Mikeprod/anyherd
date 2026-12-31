"""Build the documentation site: the docs/ Markdown as an mdBook, plus the rustdoc code reference.

Usage:  python -I scripts/docs/build_docs_site.py

Output: target/docs-site/html/ (publish this folder to GitHub Pages).
Needs mdbook on PATH and cargo. Standard library only.

The site is built in target/docs-site/src as a copy of docs/, so relative links between the
Markdown pages keep working. The chapter list below names every page on purpose: a new page
under docs/user/ or docs/ is not in the site until it is added here. The decision records are
the exception: every file in docs/adr/ is listed, folded under one menu entry.

The look of the site (colours, fonts, favicon) is in docs/site/, which becomes the book's theme folder.
"""

import re
import shutil
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # the shared scripts/repo_paths.py
from repo_paths import ROOT  # noqa: E402

DOCS = ROOT / "docs"
SITE = ROOT / "target" / "docs-site"
SRC = SITE / "src"
THEME = SITE / "theme"
HTML = SITE / "html"
COPIED_SUFFIXES = (".md", ".gif", ".png", ".svg")
NOT_PAGES = ("fixtures", "site")
ADR_FILE = re.compile(r"^\d{4}-.*\.md$")
ADR_HEADING = re.compile(r"^ADR-(\d{4}): ")
API_PAGE = "api.md"
# cargo doc --workspace writes no index at the top of target/doc, so the page points at the anyherd crate.
API_TARGET = "api/anyherd/index.html"

USER_GUIDE = [
    ("Install and pair", "user/install-and-pair.md"),
    ("Command line", "user/cli.md"),
    ("Terminal UI", "user/tui.md"),
    ("Keys", "user/keys.md"),
    ("Filters", "user/filters.md"),
    ("Move", "user/move.md"),
    ("Configuration", "user/config.md"),
    ("Troubleshooting", "user/troubleshooting.md"),
    ("Glossary", "user/glossary.md"),
]

DEVELOPER_GUIDE = [
    ("Design", "DESIGN.md"),
    ("Roadmap", "ROADMAP.md"),
    ("Status log", "STATUS-LOG.md"),
    ("Development", "DEVELOPMENT.md"),
    ("Modules", "MODULES.md"),
    ("Live tests", "LIVE-TESTS.md"),
    ("Release process", "RELEASE.md"),
    ("API reference", "API-REFERENCE.md"),
    ("API notes", "API-NOTES.md"),
]


def copy_docs():
    """Copy the Markdown and image files of docs/ into the book source, keeping the layout."""
    for source in DOCS.rglob("*"):
        if not source.is_file() or not source.name.endswith(COPIED_SUFFIXES):
            continue
        relative = source.relative_to(DOCS)
        if set(relative.parts[:-1]) & set(NOT_PAGES):
            continue
        target = SRC / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, target)


def first_heading(path):
    """Return the text of the first '# ' heading in a Markdown file."""
    with path.open(encoding="utf-8") as handle:
        for line in handle:
            if line.startswith("# "):
                return line[2:].strip()
    sys.exit(f"no '# ' heading in {path}")


def link_line(title, relative):
    return f"- [{title}]({relative})"


def adr_title(heading):
    """Shorten 'ADR-0001: Title' to '0001 Title': the parent entry already says these are ADRs."""
    return ADR_HEADING.sub(r"\1 ", heading)


def adr_entries():
    """One nested menu line for each record, so the menu can fold them under their index."""
    adr_dir = DOCS / "adr"
    names = sorted(path.name for path in adr_dir.iterdir() if ADR_FILE.match(path.name))
    return ["    " + link_line(adr_title(first_heading(adr_dir / n)), f"adr/{n}") for n in names]


def check_listed(entries):
    """Fail when a chapter named here is missing from docs/, so the list cannot drift silently."""
    for _, relative in entries:
        if not (DOCS / relative).is_file():
            sys.exit(f"build_docs_site: docs/{relative} is listed in the site but does not exist")


def write_summary():
    check_listed(USER_GUIDE + DEVELOPER_GUIDE)
    lines = ["# Summary", "", link_line("Welcome", "user/index.md"), "", "# User guide", ""]
    lines += [link_line(title, path) for title, path in USER_GUIDE]
    lines += ["", "# Developer guide", ""]
    lines += [link_line(title, path) for title, path in DEVELOPER_GUIDE]
    lines.append(link_line("Decisions (ADRs)", "adr/README.md"))
    lines += adr_entries()
    lines += ["", "# Code reference", "", link_line("Rust crates", API_PAGE), ""]
    with (SRC / "SUMMARY.md").open("w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(lines))


def write_api_page():
    """Write a chapter that forwards to the rustdoc copied into html/api/ after mdBook runs.

    mdBook reads every link in SUMMARY.md as a chapter file, so the rustdoc index cannot be listed directly.
    """
    lines = [
        "# Rust crates",
        "",
        f"The rustdoc reference is at [{API_TARGET}]({API_TARGET}).",
        "",
        "<script>",
        "  // The print page carries this chapter too, so it must not redirect.",
        f"  if (!location.pathname.endsWith('print.html')) location.replace('{API_TARGET}');",
        "</script>",
        "",
    ]
    with (SRC / API_PAGE).open("w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(lines))


def write_book_config():
    config = (
        "[book]\n"
        'title = "Anyherd"\n'
        'description = "Round up your Anytype objects. Unofficial. Not affiliated with Anytype."\n'
        'language = "en"\n'
        'src = "src"\n'
        "\n"
        "[build]\n"
        'build-dir = "html"\n'
        "create-missing = false\n"
        "\n"
        "[output.html]\n"
        'default-theme = "light"\n'
        'preferred-dark-theme = "navy"\n'
        'additional-css = ["theme/anyherd.css"]\n'
        'git-repository-url = "https://github.com/Mikeprod/anyherd"\n'
        "no-section-label = true\n"
        "\n"
        "[output.html.fold]\n"
        "enable = true\n"
        "level = 0\n"
    )
    with (SITE / "book.toml").open("w", encoding="utf-8", newline="\n") as handle:
        handle.write(config)


def run(command, cwd):
    subprocess.run(command, cwd=cwd, check=True)


def add_api_reference():
    """Build rustdoc for the workspace and place it under html/api/."""
    run(["cargo", "doc", "--workspace", "--no-deps", "--locked"], ROOT)
    shutil.copytree(ROOT / "target" / "doc", HTML / "api")


def main():
    shutil.rmtree(SITE, ignore_errors=True)
    SRC.mkdir(parents=True)
    copy_docs()
    shutil.copytree(DOCS / "site", THEME)
    write_summary()
    write_api_page()
    write_book_config()
    run(["mdbook", "build", str(SITE)], ROOT)
    add_api_reference()
    print(f"site written to {HTML}")


if __name__ == "__main__":
    main()
