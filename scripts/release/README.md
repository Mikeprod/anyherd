# Release

Helpers for the release steps in [docs/RELEASE.md](../../docs/RELEASE.md). The release entry points in `scripts/` (`release.ps1` / `release.sh`) call them.

- `changelog_notes.py`: prints the section of `CHANGELOG.md` for a version, or for `Unreleased`. The release workflow uses its output as the release notes.
