"""Check the crate layering rules from CLAUDE.md against the real dependency graph.

Rules:

1. Internal edges. A workspace crate may depend only on the crates listed for it
   in ALLOWED (CLAUDE.md, "Conventions": tui -> move -> backend -> core). This
   covers normal and dev dependencies.
2. Pure core. `anyherd-core` has no IO, async, UI or config crates
   (CLAUDE.md hard rule 4). Checked on its normal dependencies.
3. The TUI talks to Anytype only through the Backend trait. `anyherd-tui` does not
   depend on an HTTP client crate in its normal dependencies (DESIGN.md section 2).
   Its tests may use one.
4. The command-line library does not depend on the TUI. `anyherd-cli` has no edge to
   `anyherd-tui` in any dependency kind (ADR-0035). Rule 1 already forbids it; this
   rule names the reason in the message.

Usage (from the repo root): python -I scripts/checks/check_architecture.py
Exit status 0 when every rule holds, 1 otherwise, 2 when cargo metadata fails.
"""

import json
import subprocess
import sys

# Workspace crate -> the workspace crates it may depend on.
ALLOWED = {
    "anyherd-core": set(),
    "anyherd-backend": {"anyherd-core"},
    "anyherd-move": {"anyherd-backend", "anyherd-core"},
    "anyherd-tui": {"anyherd-move", "anyherd-backend", "anyherd-core"},
    # The command-line library sits beside the TUI and never depends on it (ADR-0035).
    "anyherd-cli": {"anyherd-move", "anyherd-backend", "anyherd-core"},
    # The binary wires everything together, so it may depend on any crate.
    "anyherd": {"anyherd-cli", "anyherd-tui", "anyherd-move", "anyherd-backend", "anyherd-core"},
}

# Crates that are not allowed in `anyherd-core`'s normal dependencies.
CORE_FORBIDDEN = {
    "tokio",
    "reqwest",
    "crossterm",
    "ratatui",
    "directories",
    "toml",
    "toml_edit",
    "tracing",
    "clap",
}

# Crates that are not allowed in `anyherd-tui`'s normal dependencies.
TUI_FORBIDDEN = {"reqwest", "hyper", "ureq", "isahc", "surf"}


def load_metadata():
    try:
        result = subprocess.run(
            ["cargo", "metadata", "--format-version", "1", "--no-deps"],
            capture_output=True,
            text=True,
            check=True,
        )
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"check_architecture: cargo metadata failed: {error}", file=sys.stderr)
        sys.exit(2)
    return json.loads(result.stdout)


def workspace_packages(metadata):
    members = set(metadata["workspace_members"])
    return [package for package in metadata["packages"] if package["id"] in members]


def dependencies_of(package, kind):
    """Names of the package's dependencies of `kind` (None for normal, "dev", "build")."""
    return {
        dependency["name"]
        for dependency in package["dependencies"]
        if dependency.get("kind") == kind
    }


def check(packages):
    problems = []
    names = {package["name"] for package in packages}

    for package in packages:
        name = package["name"]
        if name not in ALLOWED:
            problems.append(f"{name}: not listed in ALLOWED; add it to the rules")
            continue
        internal = {dep["name"] for dep in package["dependencies"]} & names
        for dep in sorted(internal - ALLOWED[name] - {name}):
            if name == "anyherd-cli" and dep == "anyherd-tui":
                problems.append("anyherd-cli depends on anyherd-tui: the CLI must not depend on the TUI (ADR-0035)")
                continue
            problems.append(f"{name} depends on {dep}, which the layering does not allow")

    by_name = {package["name"]: package for package in packages}
    if "anyherd-core" in by_name:
        normal = dependencies_of(by_name["anyherd-core"], None)
        for dep in sorted(normal & CORE_FORBIDDEN):
            problems.append(f"anyherd-core depends on {dep}: core must stay free of IO")
    if "anyherd-tui" in by_name:
        normal = dependencies_of(by_name["anyherd-tui"], None)
        for dep in sorted(normal & TUI_FORBIDDEN):
            problems.append(f"anyherd-tui depends on {dep}: go through the Backend trait")

    return problems


def main():
    packages = workspace_packages(load_metadata())
    problems = check(packages)
    if problems:
        print(f"check_architecture: {len(problems)} problem(s):")
        for problem in problems:
            print(f"  {problem}")
        return 1
    print(f"check_architecture: {len(packages)} crates follow the layering rules.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
