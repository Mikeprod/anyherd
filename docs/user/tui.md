# The terminal app

Start it with `anyherd`. It opens on your spaces.

## The screen

```text
┌ Spaces ──────┐╔ Objects ═════════════════════╗┌ Preview ─────────────────────┐
│> Work        │║/ to filter                   ║│Write the spike               │
│  read/write  │║> [ ] [T] Write the spike     ║│o1  ·  space s1               │
│  Personal    │║  [ ] [T] (untitled)          ║│                              │
│  read        │║                              ║│Done: [ ]                     │
│              │║                              ║│Links to: Task two            │
└──────────────┘║                              ║│Linked from: Project Alpha    │
┌ Types ───────┐║                              ║│                              │
│  Bin         │║                              ║│Description: Write the spike. │
│  Task        │║                              ║│                              │
│  Note        │║                              ║│First check the API.          │
└──────────────┘╚══════════════════════════════╝└──────────────────────────────┘
 m move highlighted to other space | ?=help                     object count: 2
```

The screen has four parts:

- **Spaces** (top left): your spaces. The highlighted one is the one you are looking at. Before each name is a badge for what your key may do there: `[R]` for read in yellow, `[W]` for read and write in green, or `[?]` in grey when Anytype did not say. The colour covers the whole badge, brackets included. On the selected row the badge is highlighted, but the space between the badge and the name is not. A space whose permission is not loaded yet has no badge, and its name lines up with the others. A shared space also shows your own role in it, for example `role: owner`. On a space your key can only read, editing, moving, restoring and deleting are refused with a message before anything is written.

Status: the `[R]` badge, the refusals on a space your key can only read, and the role line have not been checked live with a `read` key. Only a `readwrite` key and unshared spaces were read, on 2026-12-31.
- **Types** (bottom left): the first row is the **Bin**. The rows under it are the object types of the space.
- **Objects** (middle): the objects of the current space, with the filter bar above them. `j` and `k` move the highlight one object, and `PgUp` and `PgDn` move it by the number of rows on screen, stopping at the first and last object. `[ ]` is the selection box and `[T]` is the type badge. A template row (under the template type filter) has `[E]` for the template, then `[T]` for the type it applies to. A template that is the default for its type also ends with a grey `(default)`, so `[E] [T] Weekly (default)` is the default task template.
- **Preview** (right): the highlighted object, its links, and its text. A link block to an object in another space is shown after the text as a link labelled with that object's name and its space, for example `Name (in Target scratch)`. The API leaves such blocks out of the text, so Anyherd adds them, after the text or divider that comes before each block in the object, as the app shows them. After each link in the text, Anyherd adds `(mention)` for a mention, `(link block)` for a link block, or `(mention, link block)` when the object has both. If that object is in the Bin, its note also says `in Bin`, for example `(mention, in Bin)`. These notes are shown in dark grey, since they are not part of the text. A mention into another space is shown in italics instead; it gets the note `(mention, in Bin)` only when that object is in the Bin. An object deleted for good is shown as `(gone)`, whether it was in this space or another one. For a task it also shows `Done: [x]` or `Done: [ ]`, from its done checkbox. When the preview has focus (`tab`), `j` and `k` scroll it a line at a time and `PgUp` and `PgDn` a page at a time.

Press `i` to show the IDs in the Preview, and `i` again to hide them. The object and space IDs always show under the name. The IDs view adds the type's key and ID, the keys of the properties set on the object, and the ID after each object in **Links to** and **Linked from**. It is off when Anyherd starts and after a profile switch. For an object Anyherd cannot show as text, it adds the type's key only.

The **status bar** at the bottom shows the main actions on the left and `object count` on the right. On a narrow window the actions shorten first: the words `to other space` go, then the `m` hint, and `?=help` last. The count stays. Press `?` for the full list of keys.

Move between panes with `tab` and `shift+tab`. Press `t` to jump to Types.

## Selecting objects

- `space` on an object selects it, or clears the selection.
- `a` selects every object in the list. The list must be fully loaded first.
- `A` clears the selection.

Bulk actions (`g`, `m`) act only on the selected objects. A selected object that is hidden by a filter is deselected, so a bulk action never touches hidden objects.

## Filtering

- `/` opens the filter bar. Type a filter (see [Filters](filters.md)) and press `enter` to apply it. `esc` leaves the bar without applying.
- `F` clears the filter.
- In Types, `space` filters by the highlighted type. The **Bin** row shows the objects in the space's Bin. Press `space` again on an active filter to clear it.

## Editing properties

Bulk edit changes one property on many objects.

1. Highlight an object and press `e`, or select objects and press `g`.
2. Pick a property from the list. The list shows the properties every selected object's type has. The last row shows every writable property in the space.
3. Enter the value and press `enter`.
4. Anyherd shows a preview: `from -> to` for each object that will change. Objects that already have the value are listed as already set.
5. Type the number of changes and press `enter` to write them. Press `esc` before that and nothing is written.

Writes go one object at a time. If one fails, Anyherd stops and reports how many were written.

Only text, URL, email, phone, number and checkbox properties can be edited.

## The Bin

The Bin holds archived objects. Each space has its own Bin.

- Highlight the **Bin** row in Types, or press `space` on it, to list the Bin's objects.
- `R` restores the selected objects after you type their number. With nothing selected, it restores the highlighted object. Each restore writes a log to the moves folder (`<data>/anyherd/moves/<started>-<space>-restore.jsonl`); the status line shows its path, and `L` lists it as a restore from the Bin. If that log cannot be written, nothing is restored.
- `D` deletes the selected objects for good, after you type their number. With nothing selected, it deletes the highlighted object. Anyherd backs them up first, and the status line shows the backup's path (`<data>/anyherd/backups/`). If the object was created in the Anytype app, Anyherd cannot delete it and says so; delete it in the app instead.
- `m`, `e` and `g` show a notice and do nothing in the Bin. Leave the Bin first.
- `r` in the Bin does not reload at once. It shows a warning, because `R` is restore. Press `r` again to reload.

## Notices and warnings

- A **red `error:`** line is a failure. It stays until you press a key.
- The **move log** and **backup** rows under it also clear on the next key press. A mouse click on their paths does not clear them.
- A **yellow `warning:`** line is a hint, for example "Did you mean ctrl+q to quit?" when you press `q`. At start it can also show a warning about the configuration file. See [Troubleshooting](troubleshooting.md#configuration).
- An object with no name shows the first line of its text, cut at 40 characters. If it has no text, it shows `(untitled)`.

## Quitting

Press `ctrl+q` on the main list. A plain `q` does not quit, and `ctrl+c` does nothing.

## The move log

`L` opens the list of past moves, newest first. Enter opens one move's records. `j` and `k` move through them, `esc` goes back, and a second `esc` closes the viewer.

Status: checked on a live log and by hand in the app (2026-12-20).

## Moving objects

`m` starts a move. See [Moving objects between spaces](move.md).
