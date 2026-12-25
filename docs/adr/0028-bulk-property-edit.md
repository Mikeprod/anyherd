# ADR-0028: Bulk property edit

- Status: Accepted
- Date: not recorded (decided while building M3); verified live in the scratch space (API-NOTES, M3)
- Deciders: user
- Design sections: 5
- Milestones: [M3](../ROADMAP.md#milestones)
- Supersedes: none

## Context

Users need to set one property on many objects. A wrong write is hard to undo, and the
property list depends on each object's type.

## Decision

- `e` edits a property of the highlighted object. `g` edits the property of the selection.
  Both open a list of properties to pick from.
- The first list holds the writable properties that every target's type defines
  (`type_settings.property_definitions` of `GET .../types/{key}`). For a selection of mixed
  types, only the properties every type defines are listed.
- The last row, "Show all N writable properties of this space", expands the list to every
  writable property of the space. That is the only other option.
- Only text, url, email, phone, number and checkbox are writable: the formats the API has
  confirmed. Other formats are not listed.
- Enter on a property asks for its value.
- The flow reads the current values, shows a preview (`from -> to` per object, with unchanged
  objects listed as already set), and writes only after the user types the number of changes.
  The typed count is the change count, for `e` and `g` alike.
- Esc cancels until the write starts.
- Writes run one object at a time and stop at the first failure, reporting how many were written.
- Pure logic is in `core::props` and `tui::bulk`.
- Creating properties is not part of this flow. It changes the type's definition, so it is
  M9 (ROADMAP).

## Consequences

- A large selection makes one read per object before the preview appears.
- `email` and `phone` are not in the scratch space, so their writes are unconfirmed live.

## Alternatives considered

- Writing without a preview. Rejected: the preview is the only check the user has before
  the write.

## Verification

- `crates/tui/src/bulk/tests/` and `crates/core/src/props/` tests.
- Live: verified in the scratch space for the formats it contains (API-NOTES, M3).
