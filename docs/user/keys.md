# Keys

Every key the app responds to, grouped by screen. Press `?` in the app to see the short version.

## Main screen

| Key | Action |
|---|---|
| `tab` / `shift+tab` | Move focus between Spaces, Objects and Preview |
| `t` | Focus the Types pane |
| `j` `k` or arrows | Move in the focused list. In the Preview, scroll it a line at a time |
| `PgUp` `PgDn` | In Objects, move the highlight by the number of rows on screen. In the Preview, scroll it a page at a time |
| `i` | Show or hide the IDs in the Preview: the object ID and space, the type ID, the property keys and the linked object IDs |
| `/` | Open the filter bar. `enter` applies, `esc` leaves it |
| `F` | Clear the filter |
| `space` | Types: filter by the highlighted type (or the Bin row). Objects: select or deselect the object |
| `a` | Select all visible objects (after the list is fully loaded) |
| `A` | Clear the selection |
| `e` | Edit a property of the highlighted object |
| `g` | Edit a property of every selected object |
| `m` | Move the selected objects, or the highlighted one if none is selected, to another space |
| `R` | Bin only: restore the selected objects, or the highlighted one if none is selected (typed count) |
| `D` | Bin only: delete the selected objects, or the highlighted one if none is selected, for good (typed count, backed up first) |
| `r` | Reload spaces. In the Bin, press it twice |
| `L` | Open the move log |
| `p` | Switch profile. See [Switching profile](#switching-profile-p) |
| `?` | Show or hide the help |
| `ctrl+q` | Quit (on the main list only; inside a help, filter or other modal screen it does nothing) |

In the Bin, `m`, `e` and `g` show a notice and do nothing. Leave the Bin first.

## Choose the target space (`m`)

Shown after `m` when there is another space to move to. The list leaves out the current space.

| Key | Action |
|---|---|
| `j` `k` or arrows | Move through the spaces |
| `enter` | Choose the highlighted space and start the review |
| `esc` | Close the list. Nothing is moved |

## Switching profile (`p`)

Shown when the configuration has more than one profile. With one profile (the default), `p` says so and gives the command to add one: `anyherd profile add <NAME> --url <URL>`, run in a terminal. Restart Anyherd afterwards, because the app reads the profiles when it starts.

| Key | Action |
|---|---|
| `←` `→` or `h` `l` | Move along the profiles. The active one has `*`, the highlighted one has `[ ]` |
| `enter` | Switch to the highlighted profile. A profile marked `prod` first asks you to type its name, and only the exact name switches |
| `esc` | Close the picker, or go back from the name |

A switch is refused while a load or a move is still running. Wait for it to finish, then switch. A profile with no saved key says so, with the command to pair it. The status bar shows the active profile's name. After each name, the list shows what its key may do, `(read)` or `(read and write)`, when Anyherd knows it.

## Filter bar

| Key | Action |
|---|---|
| `enter` | Apply the filter |
| `esc` | Leave the bar without applying |
| `q` | Typed as text. It does not quit |

## Property edit (`e` and `g`)

| Key | Action |
|---|---|
| `j` `k` or arrows | Move through the property list |
| `enter` | Pick the property, then enter its value; at the preview, type the count and press `enter` to write |
| `esc` | Cancel. Nothing is written before the count is typed |

## Move: review

| Key | Action |
|---|---|
| `j` `k` or arrows | Move through the dependencies |
| `m` | Move the highlighted dependency with its object |
| `r` | Keep a mention pointing at the original (Reference). Offered only where it can work; see [Moving objects](move.md#2-review-the-dependencies) |
| `d` | Drop the link. The copy does not keep it |
| `M` `R` `D` | Answer every undecided row at once: `M` move, `R` reference, `D` drop. Only the undecided rows change |
| `u` | Take back the answer on the highlighted row. On a selected object, unselect it |
| `U` | Take back every answer. The selected objects stay selected |
| `enter` | Continue to the approval (if a type must be created) or the copy screen |
| `esc` | Close the review |

A template that the moved object was made from has no default answer. Press `m` (copy the template as new) or `d` (copy the object without its template link). Enter does nothing until you answer it.

## Move: approval

Shown only when a type or property must be created in the target space. Type the key of each item, in the order shown, to approve it. `esc` cancels.

## Move: copy screen

| Key | Action |
|---|---|
| digits, `backspace` | Type the number of objects, for the action the screen names: move, move for good or copy (only after `m`, `k` or `P` is chosen) |
| `m` | Move: copy, then archive the originals into the source Bin |
| `P` | Move and delete: copy, then delete the originals for good |
| `k` | Copy only: the originals stay where they are |
| `enter` | Start the run, once the action is chosen and the number is typed |
| `c` | Copy anyway, for an object that already has a match in the target |
| `h` | Hold that object out of the move. Shown only when an object already has a match in the target |
| `v` | Show or hide the comparison with the matching object |
| `m` `d` | For a template with other content in the target: copy as new, or drop the template link |
| `y` `n` | In the **Default template** dialog, shown only when a moved default would replace the target's: make it the default, or keep the target's |
| `esc` | Close the screen. Nothing is written before the run starts |

## Move log

| Key | Action |
|---|---|
| `enter` | Open the highlighted move |
| `j` `k` or arrows | Move through the list or scroll the records |
| `esc` | Back to the list. A second `esc` closes the viewer |
