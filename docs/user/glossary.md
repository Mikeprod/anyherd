# Glossary

**Backup.** A file with a copy of the originals, written before a move copies or removes any object, and before a delete from the Bin. See [Moving objects between spaces](move.md#where-the-logs-and-backups-are).

**Bin.** Where archived objects go. Each space has its own Bin. Objects in the Bin can be restored, or deleted for good.

**Copy (`k`).** A move choice that keeps the originals where they are.

**Default template.** The template a type uses for new objects. A type has one at a time.

**Dependency.** An object that another object links to, and that a move therefore asks about.

**Drop.** A dependency choice that removes the link from the copy.

**Duplicate.** A moved object that has an object with the same name and type in the target already. A file with the same name and the same contents is not a duplicate: it is reused instead. A file with the same name and other contents is a duplicate.

**Held out.** An object that a move does not copy, because its type cannot be created in the target, or because you chose to hold it out.

**Mention.** A reference to another object written inside an object's text.

**Move log.** A file that records each step of a move, one line per step. Open it with `L` in the app.

**Move and delete (`P`).** A move choice that deletes the originals for good.

**Object.** An item in a space: a note, a task, a project, and so on.

**Property.** A named value on an object, such as a date, a checkbox, or a link to another object.

**Reference.** A dependency choice that keeps a mention or a body link pointing at the original object. A property link and a file cannot use it.

**Selection.** The objects you have marked with `space` (or `a`). Bulk actions act on the selection.

**Space.** A workspace in Anytype that holds objects.

**Template.** A pre-filled object that new objects of a type can start from. An object made from a template keeps a link to it.

**Type.** The kind of an object, such as task or note. Each type has a key, a name and properties.

**Typed count.** The number you type to confirm a bulk action. It must match the number of objects the action will change.

**Verify.** The check that compares each copy with its original before an original is removed.
