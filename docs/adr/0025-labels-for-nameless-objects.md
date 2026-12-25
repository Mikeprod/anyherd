# ADR-0025: Labels for objects without a name

- Status: Accepted
- Date: 2026-12-10 (decided, user); 2026-12-12 (confirmed as built)
- Deciders: user
- Design sections: 3, 5
- Milestones: [M7](../ROADMAP.md#milestones)
- Supersedes: none

## Context

Notes in Anytype have no name in the API. An object with an empty name would show as a blank
row, which the user cannot tell apart from another blank row.

## Decision

- An object with an empty name shows the first line of its body, as plain text, cut to 40
  characters (`anyterm_core::snippet::label`).
- An object that cannot be read, or has no text, shows `(untitled)`.
- The list, the preview, the review, the copy screen and the Bin use the same label.
- The label is read with one Markdown read per nameless object when a list loads. A large
  space with many notes therefore costs one read per note.
- `name:` filters do not match a label yet ([issue 83](https://github.com/Mikeprod/anyherd/issues/83)).

## Consequences

- A list of many notes is slower to load. The cost is the reads above.
- A filter on `name:` may miss a note the user can see by its label. This is stated, not hidden.

## Alternatives considered

- Showing the object's type or id instead. Rejected: the first line is what the user recognises.

## Verification

- `anyterm_core::snippet` tests; `runtime/loads.rs` `load_labels`.
