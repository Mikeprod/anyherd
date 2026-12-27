# anyherd-move: design

Part of the [design](../../docs/DESIGN.md). The section numbers are the ones used there.
The planner (`anyherd_core::plan`) is specified in [crates/core/DESIGN.md](../core/DESIGN.md)
section 3a; this file covers the executor and the flow around it.

## 7. Move flow

The planner (`anyherd_core::plan`) and the executor (`anyherd_move`) are separate. The
planner never performs IO. Step numbers are the ones the code comments cite, so keep them.

1. **Select.** Select objects, press `m`, then pick the target space.
2. **Plan.** The planner decides what moves, what is already in the target, and which
   dependencies need a decision. Its rules, including the suggestions and when a Reference is
   allowed, are in [crates/core/DESIGN.md](../core/DESIGN.md) section 3a.
3. **Review.** A table lists each pending dependency with its origin space, type, suggested
   action and reason. Set Move, Reference or Drop per row, or in bulk. Each answer re-plans. A Reference is offered
   only where the planner allows it (core section 3a).
   Enter opens the approval of the types and properties the move must create (step 5, sub-step 0).
4. **Confirm.** A summary shows the counts of move, reference, drop and already present.
   The user types the number of objects to move. The typed count is the gate, as on the copy
   screen and in the bulk edit (ADR-0020). Typing the target name was tried and rejected.
   The copy screen's prompt names the action: move, move for good or copy (ADR-0030).
5. **Execute,** in this order. Every question is asked before the first write (ADR-0010,
   ADR-0014, ADR-0015), in the order below. The run starts after the last answer, so a cancel
   writes nothing.
   0. **Types and properties.** For each type a moved object uses, and each type of a link
      target, the user approves any type or property the target must create. A type that
      cannot be created, or whose formats clash, is held out: its objects are not copied, the
      approval and the copy screen list them, and the rest of the move goes on. Creation uses
      `core::schema::creation_steps` and `backend::apply_schema_steps` (ADR-0010).
   1. **Custom types and relations** that move are created first, so properties resolve.
   2. **Templates** of the moved types are copied, or reused when the target has an identical
      one, with `template_for` set to the type key. A same-name template with different
      content is shown as a diff for the user to choose: `m` copies it as new, `d` holds it out. The source default becomes the
      target default only when it is the source's default (ADR-0014, ADR-0015). A default that
      would replace a different target default is confirmed in its own dialog, answered with `y` (make it the default) or `n` (keep the target's).
   2a. **Icon.** An emoji icon is copied with its object. Named and image icons are not copied
      yet (ADR-0013).
   2b. **File in a body.** A file block points at a file object. The file is a dependency with
      Move or Drop. A moved file is copied first, and the block is written with the copy's id
      (ADR-0013).
   3. **Files and media.** Each moved file is downloaded from the source and uploaded to the
      target. The copy gets a new id (ADR-0013), except that Anytype returns the existing file's id
      for the same bytes (ADR-0037). A moved file with a same-named target file of the same bytes
      is reused and not uploaded (logged `reuse`); one with other bytes is a duplicate the user
      answers (ADR-0037).
   4. **Objects.** Copies are created with `template: "none"`, with the body written as blocks,
      not markdown (ADR-0011). Each old id and new id is logged before the write that uses it
      (ADR-0016). An object already in the target with the same content is reused and logged as
      `reuse`. A moved object that duplicates a target object is listed on the copy screen, and
      the run refuses it until the user presses `c` (copy anyway) or `h` (hold it out). `v` shows or hides the comparison with the matching object. A
      confirmed object is copied even when the target holds an equal one (ADR-0037).
   5. **Collections** are created after their members, with `items` mapped through the id map
      (ADR-0013).
   6. **Queries** are recreated from their stored filters (ADR-0013).
   7. **Links.** Mentions and body links are rewritten to the copies, or dropped, and logged. A
      link from an object that stays in the source to a moved one is not rewritten across
      spaces, and its original is kept (ADR-0012).
   8. **Verify** re-reads the targets, compares values and body, and checks links, counts and
      collection members (ADR-0018). It runs once, after all copies and rewrites.
   9. **Source deletion** runs only after a passing verify, as the move action the user
      chose: archive into the source Bin (`m`), delete for good (`P`), or keep the
      originals (`k`) (ADR-0019). There is no default: the copy screen refuses the run until
      one of the three is pressed. Originals that a source object outside the move still links
      to are kept and reported.
6. **Report.** Success, or the first failure, with the path to the move log. The report has
   no rollback hint: rollback is not built (ADR-0019).

**Failure handling.** Each step is idempotent: re-running a move skips objects already in the
log as copied. On failure the run stops, keeps the source objects, and shows the log with the
message "nothing was deleted". Sources are never deleted after a failed verify. An unfinished
copy found on the next run is recovered as ADR-0016 describes.

**Move log.** JSON lines in `$XDG_DATA_HOME/anyherd/moves/`, one record per action, each
synced before its side effect, created with `create_new` (ADR-0016). The log viewer lists the
moves, newest first, and reads one log's records.
