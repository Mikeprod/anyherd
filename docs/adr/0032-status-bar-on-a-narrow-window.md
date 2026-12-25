# ADR-0032: The status bar keeps the object count on a narrow window

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 5
- Milestones: [M7](../ROADMAP.md#milestones)
- Open questions: 17
- Supersedes: none (amends the layout rule of ADR-0027)

## Context

ADR-0027 puts the actions on the left of the status bar and the object count on the
right, like a spreadsheet, and asks whether the count can be cut off on a narrow window.
The count is longer than it looks: it carries the profile name, the type filter and the
loading note. The actions are about 45 columns. On a 60-column window the two no longer
fit, and the count was drawn past the right edge, so it disappeared (test
`the_count_stays_visible_on_a_narrow_window`).

## Decision

- The object count is always drawn on the right of the action row.
- The actions take the room left of the count. The longest form that fits is shown:
  1. `m move <subject> to other space | ?=help` (the full form);
  2. `m move <subject> | ?=help`, without the words `to other space`;
  3. `?=help`.
- When not even `?=help` fits, the action row shows the count alone.
- On a wide window the full form is shown, so the screens of ADR-0027 are unchanged.
- In the Bin the same rule applies to `space leaves the Bin | ?=help` and `?=help`.

## Consequences

- A narrow window loses the words first and the help tip last. The help window (`?`)
  still lists every key, so nothing is lost for good.
- The count is never cut off by the actions. A very narrow window may still cut the
  count itself, after the actions are gone.
- The layout rule is in `actions_forms` and `actions_fitting`
  (`crates/tui/src/render/status.rs`).

## Alternatives considered

- Truncate the actions with `…` so the count always fits. Rejected: a half word is harder to
  read than a shorter, whole form.
- Move the count to its own row on a narrow window. Rejected for now: it adds a row and
  changes the look on every window that is too narrow.

## Verification

- `the_count_stays_visible_on_a_narrow_window` (`crates/tui/src/render/tests/status_tests.rs`)
  draws a 60-column screen with a profile and a type filter, and checks the count and the
  type are shown.
- The existing snapshot and status tests at 80 and 90 columns are unchanged, so the full
  form is still shown on a normal window.
- Checked on screen 2026-12-20 (reported by the user); see `docs/ROADMAP.md`.

## History

- 2026-12-20: decided by the user (option 1 of the choices offered). Answers
  question 17 in `docs/OPEN-QUESTIONS.md`.
