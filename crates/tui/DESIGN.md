# anyherd-tui: design

Part of the [design](../../docs/DESIGN.md). The section numbers are the ones used there.
The command line is in [crates/cli/DESIGN.md](../cli/DESIGN.md). The move flow the screens drive
is in [crates/move/DESIGN.md](../move/DESIGN.md) (section 7).

## 5. Screens and keybindings

Layout: three panes. Types sits under Spaces on the left.

```
+-----------+---------------------------+----------------------+
| Spaces    | Objects  [filter bar]     | Preview              |
| Types     |  > item one        task   |  name, props,        |
|           |  [x] item two      note   |  outgoing links      |
+-----------+---------------------------+----------------------+
| status bar: active profile, selection, ?=help (ADR-0027)     |
+--------------------------------------------------------------+
```

The Types pane starts with a Bin row, above the types. It shows even while types load or
fail (ADR-0007).

Each space has its permission as a badge before its name, `[R]` for read, `[W]` for read and
write, and `[?]` when unknown, and the user's own role under the name when the space is shared. They are read after the space list, on start, on reload and on a
profile switch. On a space the key can only read, `m`, `e`, `g`, and `R` and `D` in the Bin show a
notice and open nothing. A read-only space cannot be chosen as a move target. A permission that
could not be read is shown as "unknown" and refuses nothing: Anytype refuses the write itself. A
role refuses nothing either, because the API documents no role values (`docs/API-NOTES.md`).

Keys

- `tab` / `shift-tab`: move focus between Spaces, Objects and Preview. Types is not in the cycle.
- `t`: focus the Types pane.
- `j` `k` / arrows: move in a list. In Preview they scroll a line at a time. The preview scroll
  resets when the selection changes.
- `PgUp` `PgDn`: in Objects, move the highlight by the number of rows on screen, stopping at the
  first and last object. In Preview, scroll a page. In Spaces and Types, nothing.
- `i`: switch the IDs view of the Preview on or off (ADR-0027). It adds the type key and id, the
  property keys, and the id of each linked object. It also adds the object id and space line under
  the name. Off at start, so the preview shows the name only.
- The preview loads once the highlight has rested on an object for 300 ms. A link target in
  another space opened in this session is shown with that space's name (ADR-0026).
- `/`: focus the filter bar. `esc` leaves it. Enter applies, Esc discards the draft.
- `space`: in Objects, toggle selection of the highlighted object; in Types, filter by the
  highlighted type or the Bin row; in Spaces and Preview, nothing. `a` selects all visible, `A` clears.
- `F`: clear the filter bar.
- `e`: edit one property of the highlighted object. `g`: set one property on the selection.
  Both open the bulk edit flow (ADR-0028).
- `m`: move the selection to another space; starts the move wizard (section 7).
- `R` and `D` in the Bin view: restore, and permanently delete, the selected Bin objects or
  the highlighted one (ADR-0007). Outside the Bin they show a notice. In the Bin, `m`, `e` and `g`
  show a notice, and `r` must be pressed twice before the reload.
- `L`: the move log viewer (ADR-0019).
- `p`: switch profile (ADR-0021). A prod profile asks for its name first.
- Clicking the move log path in the status line opens the file. The mouse is captured, so
  Shift-drag selects text in most terminals.
- `r`: reload from the backend.
- `?`: help overlay. `Ctrl+Q`: quit, on the main list only (ADR-0027, ADR-0029).
- On a narrow window the status bar keeps the object count and shortens the actions (ADR-0032).

Keys for the copy screen, the approval screen and the review are shown in those screens.
Their rules are in section 7.

## 6. State and update loop

Elm-style. One `AppState`, one `Msg` enum, one pure `update(state, msg) -> (state, Vec<Cmd>)`.
Side effects run as `Cmd`s on tokio tasks and report back as `Msg`s. `render` is a pure
function of state. No IO in `update` or `render` (ADR-0004).

```rust
enum Msg {
    Key(KeyEvent),
    SpacesLoaded(Result<Vec<Space>, String>),
    ObjectsLoaded { /* space, type, generation, offset, result */ },
    CopyProgress { /* target, done, total */ },
    CopyFinished { /* target, log, result */ },
    // ...
}
```

The exact variants are in `crates/tui/src/update/msg.rs`.
