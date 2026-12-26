# Checks

The checks that CI and `scripts/check.ps1` / `scripts/check.sh` run on the repository. Each one exits 0 when its rule holds and 1 otherwise. Run them from the repository root, for example `python -I scripts/checks/check_adr.py`.

- `check_adr.py`: decision records in `docs/adr/` and the roadmap in `docs/ROADMAP.md` are consistent.
- `check_app_version.py`: dated live findings in `docs/API-NOTES.md` name the Anytype app version.
- `check_architecture.py`: the crates follow the layering rules in `docs/DESIGN.md`.
- `check_commit_messages.py`: commit subjects are Conventional Commits. Used by the commit-msg hook and CI.
- `check_links.py`: relative links in `README.md` and `docs/user/` resolve.
- `check_modules_map.py`: `docs/MODULES.md` lists every source file.
