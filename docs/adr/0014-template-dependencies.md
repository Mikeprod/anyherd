# ADR-0014: Templates reached as dependencies, and their defaults

- Status: Accepted
- Date: 2026-12-09 (source_object and default rules); 2026-12-12 (no suggested decision; the copy-screen question); 2026-12-17 (the copy-screen dialog and the choice that replaces the default question); 2026-12-18 (the default-question refusal rules)
- Deciders: user
- Design sections: 3, 7 (step 2)
- Open questions: 12
- Supersedes: the Move-by-default rule for a template (2026-12-07) and the "suggested first" rule (2026-12-09)

## Context

Anytype holds templates as their own kind, not as objects. An object created from a
template keeps a `source_object` property that holds the template's id. That property
is an object-valued property, so the planner reads it as a dependency. A template has a
default per type, and only one template is the default at a time.

## Decision

- **Templates are not objects.** The Objects list and the object counts leave them out.
  They show only under the template type filter, each with its type badge and, in the
  list, a second badge for the type it applies to. A template that is its type's default
  ends with a grey `(default)` after its name. Other templates have no marker.
- **Dependency, no default.** A template reached through `source_object` is listed in the
  review, with no suggested decision. It is shown as "undecided, no default". The run
  refuses it until the user answers Move (`m`) or Drop (`d`), before any write. The copy
  screen asks only about a same-name template with other content (ADR-0015).
- **New id.** A template moved to the target gets a new id, as an object does.
- **Default follows the source.** A template that is the default of its type in the source
  is made the default in the target. A template that is not the default in the source never
  changes the target's default, so the move never clears one. Setting a default uses
  `PATCH .../types/{key}` with `default_template` (API-NOTES, "Default template, live"). The
  move checks `template_for` before it sets one, since the API accepts a template made for
  another type.
- **Default question.** When a moved source default would replace a different target
  default, a separate dialog asks the user. It shows the type, the current default, the
  moved template, and what `y` and `n` do, in full. `y` makes the copy the default; `n`
  keeps the target's default and still copies the template. The dialog is shown only in
  that case. The run refuses an unanswered default, and an answer does not apply if the
  target's default changed after it was given. The command line refuses this case, since
  it cannot ask.
- **Copies point at the target template.** `source_object` of a copied object targets the
  template it was created from: the type default, or the template picked in the
  collection's New. That template must exist in the target before the object is copied. It
  is either a copy made in the same run, or the reused target duplicate (ADR-0015). A copy's
  `source_object` is a stored value. The move does not change any type to add it: the
  `task` type does not list `source_object`, so type-scoped queries ignore it. A cross-space
  write of `source_object` is refused (400), so the copy links only to a template in the
  target (API-NOTES, "source_object write, live").
- **Each template moves once.** A repeat move reuses the copy and does not create a second one.
- Nothing is written before the last answer (ADR-0019).

## Consequences

- A template can hold up a move until the user answers it. This is deliberate: the
  template's default is a data-safety choice.
- Drop removes the copy's `source_object`. The copy keeps no template link.

## Alternatives considered

- Move by default. Rejected by the user on 2026-12-12 (option 1): the default is a
  data-safety choice, and it needs the user.
- Reference by default. Not allowed: a property cannot hold a link across spaces (ADR-0009).

## Verification

- `crates/move/src/exec/template_copy.rs` and its tests; live: `live_templates.rs` and the
  template probes in `crates/move/tests/live_decisions.rs` (ignored).
- Live probe, 2026-12-09: an object created from a template holds the template's id in
  `source_object`, and its body holds the template's blocks.
