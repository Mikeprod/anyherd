#!/usr/bin/env bash
# Cut a release: bump the version, date the CHANGELOG.md [Unreleased] section,
# run the local checks, commit, and create the tag.
#
# Usage (from anywhere):
#   bash scripts/release.sh 0.2.0
#
# It does NOT push. After it finishes, push the commit and the tag yourself;
# pushing the tag starts .github/workflows/release.yml, which publishes the release.
# See docs/RELEASE.md. Windows: scripts/release.ps1 does the same steps.

set -euo pipefail

cd "$(dirname "$0")/.."

die() {
    echo "error: $*" >&2
    exit 1
}

step() {
    echo "==> $*"
}

if [ "$#" -ne 1 ]; then
    echo "usage: bash scripts/release.sh VERSION   (for example 0.2.0)" >&2
    exit 2
fi
version=$1
tag="v$version"

if ! [[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
    die "version '$version' must look like 0.2.0 or 0.2.0-rc.1"
fi

branch=$(git rev-parse --abbrev-ref HEAD)
if [ "$branch" != "main" ]; then
    die "releases are cut from main; you are on '$branch'. Merge first."
fi
if [ -n "$(git status --porcelain)" ]; then
    die "the working tree is not clean. Commit or stash your changes first."
fi
if git rev-parse -q --verify "refs/tags/$tag" > /dev/null; then
    die "the tag $tag already exists."
fi

# The changelog's [Unreleased] section must have entries; it becomes this release's notes.
if ! grep -q '^## \[Unreleased\]' CHANGELOG.md; then
    die 'CHANGELOG.md has no "## [Unreleased]" heading.'
fi
if ! python3 -I scripts/release/changelog_notes.py Unreleased > /dev/null; then
    die 'the [Unreleased] section of CHANGELOG.md is empty. Add the release notes first.'
fi

# From here on, files are edited. If anything fails before the commit, restore them.
committed=0
restore_on_failure() {
    if [ "$committed" -eq 0 ]; then
        echo "release failed; restoring Cargo.toml, Cargo.lock and CHANGELOG.md" >&2
        git checkout -- Cargo.toml Cargo.lock CHANGELOG.md 2> /dev/null || true
    fi
}
trap restore_on_failure EXIT

date_today=$(date +%Y-%m-%d)
python3 -I - "$version" "$date_today" << 'PY'
import re
import sys

version, date = sys.argv[1], sys.argv[2]

with open("Cargo.toml", encoding="utf-8", newline="") as handle:
    manifest = handle.read()
manifest, count = re.subn(r'(?m)^version = "[^"]+"', f'version = "{version}"', manifest, count=1)
if count != 1:
    sys.exit("could not find the version line in Cargo.toml")
# The inter-crate path dependencies carry a version for crates.io; keep them equal to the workspace version.
manifest, pins = re.subn(r'(?m)^(anyherd-\w+ = \{ path = "[^"]+", version = )"[^"]+"',
                         lambda m: f'{m.group(1)}"{version}"', manifest)
if pins != 5:
    sys.exit(f"expected 5 inter-crate version pins in Cargo.toml, found {pins}")
with open("Cargo.toml", "w", encoding="utf-8", newline="") as handle:
    handle.write(manifest)

with open("CHANGELOG.md", encoding="utf-8", newline="") as handle:
    changelog = handle.read()
heading = "## [Unreleased]"
changelog = changelog.replace(heading, f"{heading}\n\n## [{version}] - {date}", 1)
with open("CHANGELOG.md", "w", encoding="utf-8", newline="") as handle:
    handle.write(changelog)
PY

step "Update Cargo.lock"
cargo update --workspace
step "Format check"
cargo fmt --all --check
step "Clippy"
cargo clippy --workspace --all-targets --locked -- -D warnings
step "Tests"
cargo test --workspace --locked
step "Module map"
python3 -I scripts/checks/check_modules_map.py
step "Release notes"
python3 -I scripts/release/changelog_notes.py "$version" > /dev/null

step "Commit"
git add Cargo.toml Cargo.lock CHANGELOG.md
git commit -m "chore(release): $tag"
committed=1

step "Tag"
git tag -a "$tag" -m "anyherd $tag"

echo
echo "Created commit and tag $tag locally. Nothing has been pushed."
echo "To publish the release, run:"
echo "  git push origin main"
echo "  git push origin $tag"
