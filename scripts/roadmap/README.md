# Roadmap

Keeps the GitHub milestones and issues in step with the planned items. The items are in `roadmap_items.json`, and the status of each milestone is in [docs/ROADMAP.md](../../docs/ROADMAP.md).

- `roadmap_sync.py`: prints the plan by default and changes nothing. Pass `--apply` to carry it out, and `--release 0.3` to limit it to one release.
- `roadmap_items.json`: the planned items that `roadmap_sync.py` reads.
