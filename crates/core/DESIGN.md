# anyherd-core: design

Part of the [design](../../docs/DESIGN.md). The section numbers are the ones used there, so
"section 3" in a code comment means this file's section 3.

## 3. Domain model

The types below are in `anyherd-core`, `crates/core/src/lib.rs`.

```rust
pub struct Space { pub id: SpaceId, pub name: String }

pub struct ObjectType { pub key: String, pub name: String }
// The type row has no id in the spec, so the key identifies it (API-NOTES).

pub struct ObjectSummary {
    pub id: ObjectId,
    pub space: SpaceId,
    pub name: String,
    pub type_key: String,        // empty when the list row did not say
    pub template_for: Option<String>, // templates only: the type they apply to
    pub template_default: bool,       // templates only: default of their type
}
```

Notes have no name in the API. Their label is the first line of the body (ADR-0025).
Templates are their own kind and are not returned by the normal object search (ADR-0014).

Object values and outgoing references are read through the backend. The planner reads only
the node it is given (`Node`, section 3a), so changes to how links are stored stay local
(ADR-0012).

## 4. Filter language

Space-separated terms, all ANDed. Unknown keys are errors, shown in the filter bar.

```
type:task  name:roadmap  -archived  space:Work  type=task
```

- `key:value` is a substring match; `key=value` an exact match; `-key:value` a negation.
- Values with spaces are quoted: `name:"road map"`.
- `type` is matched against type keys and names, with the ranking in ADR-0005.
- `archived` shows the Bin. `tag` and `status` parse, and `check_supported` refuses them, so the bar and
  `anyherd list` say they are not available until the API location of that data is confirmed
  ([issue 82](https://github.com/Mikeprod/anyherd/issues/82)). The refusal is tested in the parser tests, in the bar
  test and in the `anyherd list` tests.
- The selection is always a subset of the visible objects. Bulk actions never act on hidden
  objects.

The same filter string drives the filter bar and `anyherd list --filter` (ADR-0005). The
parser is in `anyherd_core::filter` and is covered by table tests.

## 3a. Move planner

The planner decides what a move does with each object. It is `anyherd_core::plan`
(`crates/core/src/plan.rs`). It is pure: it reads only the `Graph` its caller has filled, and it
does no IO. When it needs an object the graph does not hold, it says so, and the caller reads the
object and plans again. The records are ADR-0008 (planning and review), ADR-0009 (reference rules),
ADR-0012 (links) and ADR-0014 (templates). The steps that use the plan are in
[crates/move/DESIGN.md](../move/DESIGN.md) section 7.

Inputs

- `Graph`: the objects read so far, by id. Each `Node` has its id, space, name, type key and outgoing
  references (`refs`). The graph also holds which objects are in the Bin, and, for each pair of objects,
  the ways one links to the other (`Via`: property, mention, body link, file block or collection member).
- `Request`: the selected roots and the target space.
- `Decisions`: the user's answers by object id. An answer for a root is ignored, since roots always move.
- `MissingPolicy`: what to do with a dependency that has no answer. The terminal app and the command
  line both use `Ask`, which leaves it pending.
- A reuse map (`plan_with_reuse`): each dependency template that the target already has, identical,
  mapped to the target's template.

Output

- `to_move`: the roots and the dependencies decided Move, in discovery order.
- `reused`: templates the copy reuses from the target. They are also in `to_move`, but `copy_count`
  leaves them out.
- `already_in_target`, `references`, `dropped`, `in_bin`: where each other dependency ends.
- `pending`: dependencies that need an answer. Each has its suggestion, the first object that links to
  it, the ways the moved objects link to it, and whether a Reference is allowed.
- `needs_fetch`: referenced objects the graph does not hold. The caller reads them and plans again.

Rules

1. **Source space.** It is the space of the roots that are not already in the target. The planner
   refuses with no roots, a root it does not hold, roots from more than one space, or no root outside
   the target.
2. **Roots.** A root in the target is listed as already in the target. A root in the Bin is dropped and
   listed as in the Bin, so it is never moved. Any other root moves.
3. **Walk.** The planner follows the outgoing references from the roots, breadth first. Each object it
   reaches is handled once:
   - in the target: listed as already in the target, with no question;
   - in the Bin: dropped and listed as in the Bin, with no question (open question 3, GitHub issue #159);
   - an identical template the target already has: listed as reused and walked on, with no question;
   - otherwise, the user's answer if there is one, else the policy. Move walks on, Reference and Drop
     are listed, and no answer under `Ask` makes it pending.
4. **Suggestion.** A pending object is suggested Move. A template is suggested nothing, since its
   default is open (open question 12, GitHub issue #168).
5. **Reference only where allowed.** A Reference is allowed only when every way the moved objects link
   to the dependency is a mention or a body link. A property, a file block, a collection member, or a
   link of unknown kind makes it not allowed (ADR-0009). A property or body link from a copy cannot keep
   pointing at a source object.
6. **Hold out.** `hold_out` removes objects from `to_move`, lists them as dropped, and removes them from
   the roots. The move uses it when the user holds out a duplicate or a type.
7. **Same inputs, same plan.** The planner keeps no state between calls. The caller re-plans after each
   answer.
