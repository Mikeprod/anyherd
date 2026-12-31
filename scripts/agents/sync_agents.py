#!/usr/bin/env python3
"""Keep the Claude Code copies of the agents in step with their folders.

Each agent lives in agents/<name>/: agent.md is its prompt (with frontmatter) and
CONTEXT.md is its contract. Claude Code only loads agents from .claude/agents/, so
each agent.md is copied there as .claude/agents/<name>.md. The copy is generated;
edit agent.md, never the copy.

Usage (from the repo root):
    python -I scripts/agents/sync_agents.py           # write the copies
    python -I scripts/agents/sync_agents.py --check   # exit 1 when a copy is missing, stale or stray
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # the shared scripts/repo_paths.py
from repo_paths import ROOT  # noqa: E402

AGENTS_DIR = ROOT / "agents"
COPY_DIR = ROOT / ".claude" / "agents"


def agent_names() -> list[str]:
    """Folder names under agents/ that hold an agent.md, sorted."""
    return sorted(p.parent.name for p in AGENTS_DIR.glob("*/agent.md"))


def frontmatter_name(text: str) -> str | None:
    """The name: value in the leading --- block, or None when there is none."""
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    for line in lines[1:]:
        if line.strip() == "---":
            return None
        key, sep, value = line.partition(":")
        if sep and key.strip() == "name":
            return value.strip()
    return None


def problems(names: list[str]) -> list[str]:
    """Structural errors that stop the copy: a missing contract or a wrong name."""
    errors = []
    for name in names:
        folder = AGENTS_DIR / name
        if not (folder / "CONTEXT.md").is_file():
            errors.append(f"agents/{name}/CONTEXT.md is missing")
        declared = frontmatter_name((folder / "agent.md").read_text(encoding="utf-8"))
        if declared != name:
            errors.append(f"agents/{name}/agent.md must declare name: {name} (found {declared!r})")
    return errors


def expected_copies(names: list[str]) -> dict[Path, bytes]:
    """The bytes each .claude/agents file must hold, keyed by its path."""
    return {COPY_DIR / f"{name}.md": (AGENTS_DIR / name / "agent.md").read_bytes() for name in names}


def check(names: list[str]) -> list[str]:
    """Differences between the expected copies and what is on disk."""
    expected = expected_copies(names)
    diffs = []
    for path, data in expected.items():
        if not path.is_file():
            diffs.append(f"missing: {path.relative_to(ROOT)}")
        elif path.read_bytes() != data:
            diffs.append(f"stale: {path.relative_to(ROOT)}")
    if COPY_DIR.is_dir():
        for path in sorted(COPY_DIR.glob("*.md")):
            if path not in expected:
                diffs.append(f"stray (no agents/ folder): {path.relative_to(ROOT)}")
    return diffs


def write(names: list[str]) -> None:
    """Write every expected copy and remove copies whose folder is gone."""
    COPY_DIR.mkdir(parents=True, exist_ok=True)
    expected = expected_copies(names)
    for path, data in expected.items():
        path.write_bytes(data)
    for path in COPY_DIR.glob("*.md"):
        if path not in expected:
            path.unlink()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="fail instead of writing")
    args = parser.parse_args(argv)

    names = agent_names()
    errors = problems(names)
    if errors:
        for error in errors:
            print(f"sync_agents: {error}", file=sys.stderr)
        return 1

    if args.check:
        diffs = check(names)
        for diff in diffs:
            print(f"sync_agents: {diff}", file=sys.stderr)
        if diffs:
            print("sync_agents: run python -I scripts/agents/sync_agents.py", file=sys.stderr)
            return 1
        print(f"sync_agents: {len(names)} agent copies are in step")
        return 0

    write(names)
    print(f"sync_agents: wrote {len(names)} agent copies")
    return 0


if __name__ == "__main__":
    sys.exit(main())
