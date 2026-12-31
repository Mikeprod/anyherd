# Moving objects between spaces

A move copies objects from one space to another, together with the objects they link to. Then it removes the originals, if you choose so.

Read this whole page before your first move. Use a test space first.

## What a move does

1. **Copies** each object into the target space, with its name, properties, text and emoji icon. A file in an object's text (a file, image, video, audio or PDF block) is copied with it, as a dependency. A named icon, an image icon or a colour is not copied yet: the copy has no icon for those.
2. **Checks** each copy against its original.
3. **Removes the originals**, only if you chose to move (not to copy) and the check passed.

You choose what happens to the originals on the copy screen:

| Choice | Key | Result |
|---|---|---|
| Move | `m` | The originals are archived into the source space's Bin. You can restore them from there. This is the default. |
| Move and delete | `P` | The originals are deleted for good. Nothing is left to restore. |
| Copy | `k` | The originals stay where they are. |

Use `m` unless you have a reason not to.

## Before any object is copied

- **A backup is always taken.** Before any copy, Anyherd writes the originals to a backup file. If the backup cannot be written and checked, the move stops and no object is copied or removed. New types and properties that you approved in the app (step 3) are created before the backup, so they stay in the target. There is no setting to turn the backup off.
- **The copies are checked.** Before an original is archived, Anyherd compares the copy's name, type, property values and text with the original. If they differ, nothing is archived, and the log records the failure. Text containing mentions is not compared, because it is read back in a different form.
- **Bin objects are never moved.** A link to an object in the source Bin is dropped from the copy. The copy screen names it before you confirm.
- **An original can be kept.** If an object that stays in the source still links to an original, that original is not deleted. The result lists it.

## Step by step

### 1. Select and start

Select the objects (see [Selecting objects](tui.md#selecting-objects)) and press `m`. Choose the target space from the list. Your key must be able to write to both spaces: `m` is refused on a space it can only read, and a target marked `(read)` cannot be chosen.

### 2. Review the dependencies

Anyherd reads the objects the selection links to and lists each one as a dependency. For each, choose:

The review shows the three answers on one row, just above the list: `[m] Move`, `[r] Reference` and `[d] Drop`. The answer the highlighted row already has is highlighted. `[r] Reference` is greyed out on a row that cannot keep a Reference (a property link or a template link). Selected objects and objects in the Bin cannot be answered, so all three are greyed out on them.

Each dependency row has a **Reason** column: how the object links to it, as `mention`, `link block`, `embedded file`, `property <name>` or `collection member`. The **Suggestion** column shows the suggested answer (`move`) while a row is undecided. A template has no suggestion, so it shows `none`, and the user decides it. The **From** column, at the end, names the object that first links to it. Selected objects have no reason or suggestion, since you chose them. The review needs a terminal at least 100 columns wide, or the rows wrap.

- **Move** (`m`): copy it to the target with the object. This is the usual choice, and it is suggested when the dependency is in the source space. `[m] Move` is greyed out when the source space cannot answer for the object (for example, a mention to an object in another space or in the target). Choose Reference for it instead: the mention keeps pointing at the object. A dependency that is already in the target is listed as `already in the target, not moved`. It is greyed out and cannot be answered: it stays where it is.
- **Reference** (`r`): keep the link pointing at the original object. A mention can keep it, but only as text: the copy has the mention's text with no link to the original. A body link (a link block in the text) can keep it too: the copy writes that link as text pointing at the original, so the link block's card style is not kept. A property link cannot keep it, because Anytype does not allow a property to link across spaces, so Reference is not offered for it. A body link to an object that is in neither the source nor the target space (for example, one in a space your API token does not select) can only be dropped: Move and Reference are not offered for it, and the link keeps its text as plain text.
- **Drop** (`d`): the copy does not keep the link.

A file in an object's text is a dependency too: the review lists it, with **Move** or **Drop**. It cannot be kept as a Reference, so Reference is not offered for it. A mention or a body link to an object that was deleted for good is decided Drop for you, and it is not asked about. Its row shows as dropped, and the copy keeps the mention's text as plain text. A property link to such an object is not decided for you: the setup stops with a notice that the object could not be read.

`M`, `R` and `D` answer every undecided row at once: `M` move, `R` reference, `D` drop. `U` takes back every answer. `u` takes back the answer on the highlighted row. Each answer can add more dependencies, so the list may grow.

Templates behave differently. A template that the moved object was made from has **no default answer**. Choose `m` to copy the template as a new one, or `d` to copy the object without its template link. Enter does nothing until you answer it.

Press `enter` when every row is answered.

### 3. Approve new types and properties

If the target lacks a type or a property that the move needs, the approval screen lists each one. Type the key of each item, in the order shown, to approve it. Nothing is created without your approval. The last approval creates them in the target straight away, before the copy screen and the backup. If you then cancel the move, they stay there.

If a type cannot be created in the target (for example, it exists there with different properties), its objects are **held out**: they are not copied, and the rest of the move goes on. The copy screen lists them.

The approval screen appears only when something must be created.

### 4. The copy screen

The copy screen shows the three choices for the originals on one row, just under its first line: `[m] Move and bin`, `[k] Copy` and `[P] Move for good`. The one you chose is highlighted. Choose one before you type the number of objects: until you choose, digits are refused and the copy screen asks for the choice first. `enter` does nothing until both are done.

The first line of the copy screen says what is copied and where, and that every copy is logged. The copy screen shows the counts. Objects in the Bin that are not copied are listed by name, one to a line:

- objects to copy, links kept, links dropped, objects in the Bin that are not copied,
- objects already in the target, which are reused rather than copied again,
- **duplicates**: objects in the target with the same name and type as an object you are moving. A file with the same name and other contents is a duplicate.
- **reused files**: a moved file with the same name and the same contents as a file already in the target. Nothing is uploaded, and the copy's links point at the file in the target. The copy screen lists each one in yellow as "held since it already exists". The first 4 are shown, then a line says how many more there are.

For each duplicate, choose:

- `c`: copy anyway, creating a second object with the same name. This applies to objects other than files, which are copied even when the target already holds an identical one.
- `h`: hold it out.
- `v`: show or hide a comparison with the matching object.

Then choose what happens to the originals (`m`, `P` or `k`). The screen then names the action and asks for the number of objects, for example "Type 3 to move for good and press enter." Type that number, and press `enter`. No object is copied or removed until then. `esc` closes the screen without copying anything.

The templates are settled before the objects are copied, in this order: the templates, then the defaults, then the objects. None of them is written until you answer the last question.

Templates are matched by name and content. A template in the target with the same name, type, content and property values is reused, and is not copied again. The review plans that template as a move without asking, so it does not show as undecided. When you highlight that template row, the review lists how it differs from the target's copy. A property marked `(not copied)` stays behind, such as the date the template was added. If a template in the move has the same name as a template in the target but different content, the screen shows the difference. Choose `m` to copy it as new, or `d` to drop the template link.

If a moved template is the default for its type and the target type already has a different default, a **Default template** dialog opens over the copy screen. It shows the full question. `y` makes the moved template the default, `n` keeps the target's, and `esc` leaves the copy screen without a run. The dialog opens only in this case. Without a conflict in the defaults, no default question is asked.

### 5. The result

The result shows the counts, what happened to the originals, and the paths of the move log and the backup. If the run failed, it says where it stopped and that nothing was deleted after the failure.

## Refusals

Some moves are refused before any object is copied:

- A collection that holds another collection. The message names the inner collection.

If a refusal stops your move, the message says what to change. No objects are changed, and the run leaves no move log or backup behind, so none is shown.

## Undoing a move

Anyherd has no rollback command yet.

- **With `m`:** the originals are in the source space's Bin. Open the Bin view and press `R` to restore them. The copies in the target space remain, and you must delete them by hand in Anytype.
- **With `P`:** the originals are deleted for good. The backup file is the only copy of their data. Anyherd has no command to restore from it yet.
- **With `k`:** nothing was removed. Delete the copies in the target by hand if you do not want them.

Keep the backup and the move log until you are sure the move is what you wanted.

## Where the logs and backups are

Each move writes two files:

- the **move log**, a record of every step, and
- the **backup**, a copy of the originals before any change.

Neither file is overwritten. Their names contain the start time and the two spaces.

Anyherd uses the first of these that is set, on any system:

| If this is set | Folder |
|---|---|
| `XDG_DATA_HOME` | `$XDG_DATA_HOME/anyherd/` |
| `HOME` | `$HOME/.local/share/anyherd/` |
| `HOME` is not set (the usual case on Windows) | `%USERPROFILE%\.local\share\anyherd\` |

Move logs and restore logs are in the `moves` folder, and backups are in `backups`. On Windows the folder is under your user profile, even though it is not the usual Windows location. Open the **move log viewer** with `L` in the app to read a move's records.

Deleting a Bin object for good (`D` in the Bin) also writes a backup first, in the same folder.

## Command line

The command line has the same steps and the same safety checks. It runs the plan without the review, so it refuses what needs an answer. See [Command line](cli.md#anyherd-move).
