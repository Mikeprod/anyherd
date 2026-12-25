# ADR-0010: Creating types and properties in the target

- Status: Accepted
- Date: 2026-12-06 (the approval is decided, and the closing condition set); 2026-12-07 (closed by the user); 2026-12-15 (camel-case built-in keys); 2026-12-16 (sections kept; a type's plural name); 2026-12-16 (aligned keys on the target type)
- Deciders: user
- Design sections: 7 (step 0)
- Open questions: 5
- Supersedes: none

## Context

A moved object's type, and the types of the objects it links to, must exist in the
target with the same properties. Anytype may hold a type with the same key and
different properties, and creating a type or property changes the space's schema,
not one object. The user must approve each schema change.

## Decision

Step 0 runs before any copy:

- For every type a moved object uses, and every type of a link target:
  - If the target has no type with that key, the user must approve its creation. It is
    not created without approval.
  - If the target has a type with that key, its properties are compared (read from both
    spaces). If the target lacks properties, the user may create them. Only the
    approved ones are created.
  - If the property formats or the type itself differ, the type is not decided here.
    Its objects are held out of this move and listed, and the rest of the move goes on.
    Changing that type in the target is not built.
- The questions come before the first write, in the run's order: type creation (step
  0), templates (step 2), defaults (step 2, only on a conflict), then objects. The run
  starts after the last answer, so a cancel writes nothing (ADR-0019).
- The approval screen (`tui::schema_flow`) opens from Enter in the review, and lists each
  creation. The user types the key of each one, in the order they run, to approve them.
  The last key starts the creations. A type that cannot be created is held out as above.
- Creation uses `core::schema::creation_steps` (pure, tested), run by
  `backend::apply_schema_steps`, which stops at the first failure.
- A source built-in named in camel case (`lastOpenedDate`) is mapped to the target's
  snake-case key (`last_opened_date`) before the comparison, so the built-in is reused
  and never created. The target type's own definitions are aligned the same way, since a
  type may store the camel-case key on either side (`core::schema::align_built_in_keys`).
- Each property keeps its section (`featured`, `hidden`, or the body) from the source,
  on create and on `add_property`.
- A type created by step 0 takes the source's plural name. An existing target type keeps
  its own.
- Routes: `POST .../types` creates a custom type, `POST .../properties` creates a
  property, `add_property` on `PATCH .../types/{key}` adds one to a type, and archive is
  `DELETE` on each (API-NOTES, "Types and properties, create and archive, live").

## Consequences

- No schema change happens without the user typing its key.
- A held-out type's objects are not copied, and the copy screen lists them.

## Alternatives considered

- Creating missing types silently. Rejected: it changes the target's schema.
- Changing a clashing type in the target in the same run. Not built; it needs its own
  approval flow (phase two).

## Verification

- Live: `the_approval_creates_the_missing_type_and_property_and_then_copies` and
  `a_clashing_type_is_held_out_and_the_rest_is_copied` (ignored,
  `crates/tui/src/runtime/live_tests/copy_live.rs`), and `crates/backend/tests/live_schema.rs`.
- Unit: `core::schema` tests, `crates/tui/src/schema_flow/tests/`.
