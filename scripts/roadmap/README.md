# Roadmap

Keeps the GitHub milestones and issues in step with the planned items. The items are in `roadmap_items.json`, and the status of each milestone is in [docs/ROADMAP.md](../../docs/ROADMAP.md).

- `roadmap_sync.py`: prints the plan by default and changes nothing. Pass `--apply` to carry it out, and `--release 0.3` to limit it to one release.
- `roadmap_items.json`: the planned items that `roadmap_sync.py` reads.

## Format of `roadmap_items.json`

The file is one JSON object with four keys:

| Key | Value |
|---|---|
| `schedule` | `start`: the first day of the plan (`YYYY-MM-DD`). `days`: the number of days for each size. Only `--reschedule` reads it. |
| `releases` | A list. Each release has `version`, `name`, `gate` and `scope`, all text. `gate` and `scope` may be empty. They make the title and the description of the milestone. |
| `fields` | The allowed values of the project fields `Status`, `Theme`, `Risk` and `Size`. |
| `items` | The list of planned items. |

### An item

```json
{"key": "example-item", "release": "0.4", "title": "Title of the issue", "start": "2027-01-25", "target": "2027-01-26", "size": "Medium", "theme": "Safety net", "risk": "Low",
 "status": "Needs decision", "type": "Task", "labels": ["documentation"],
 "today": "What happens now.",
 "change": ["First change.", "Second change."],
 "decisions": ["The question. Options: A or B. Recommended: A."],
 "note": "Anything else.",
 "parent": "restore", "blocked_by": ["safe-settings"], "blocked_by_issues": [175]}
```

| Key | Required | Value |
|---|---|---|
| `key` | yes | A unique id, with lowercase letters, digits and `-`. It is written in the issue as a hidden marker, so do not change it once the issue exists. |
| `release` | yes | The `version` of a release, or `null` for later, with no release yet. |
| `title` | yes | The title of the issue. It must be unique. |
| `start`, `target` | no | The dates of the item (`YYYY-MM-DD`). `--reschedule` works them out again. |
| `size` | see below | A value of `fields.Size`. Leave it out when other items name this one as their `parent`. |
| `theme`, `risk` | no | A value of `fields.Theme` and of `fields.Risk`. |
| `status` | no | A value of `fields.Status`. Without it, the item is `Backlog`. |
| `type` | no | The name of a GitHub issue type. |
| `labels` | no | A list of label names that exist in the repository. |
| `today` | no | What happens now. |
| `change` | no | A list. Each entry becomes a bullet under "Change". |
| `decisions` | no | A list of open questions. Each entry becomes a checkbox under "Decisions needed first". It does not set the status, so also set `"status": "Needs decision"`. |
| `note` | no | Text at the end of the issue. |
| `parent` | no | The `key` of the item this one is part of. |
| `blocked_by` | no | A list of item keys. |
| `blocked_by_issues` | no | A list of issue numbers, for issues that are not items, such as open questions. Only the open ones are linked. |

Rules for `--reschedule`:

- Every item in a release needs a `size`, unless it is the `parent` of others. The size must be in `schedule.days`, which has no `Large` today.
- Keep `"title"`, `"start"` and `"target"` next to each other, in this order and on one line. The script replaces the dates in the text of the file and does not find them in another layout.

After the first run, edit an issue on GitHub. The script only adds what is missing and never changes the text of an issue that exists. To check the file, run `python -I scripts/roadmap/roadmap_sync.py`: it stops with the mistakes it finds, such as an unknown release, item or field value, and writes nothing.
