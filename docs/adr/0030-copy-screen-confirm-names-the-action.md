# ADR-0030: The copy screen's confirm names the action

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 5, 7, 8 (`docs/OPEN-QUESTIONS.md`, question 16)
- Supersedes: none

## Context

The copy screen offers three actions for the originals: `m` (move: archive them into the
source Bin), `P` (move and delete them for good) and `k` (copy: leave them). Once one was
chosen, the confirm prompt, the status-bar hint and the wrong-count error all still said
"copy". A `P` run therefore asked the user to type a count next to the word "copy", even
though it deletes the originals. ADR-0027 left the wording open.

## Decision

- The confirm prompt names the chosen action with its verb:
  - `m` shows "Type N to move and press enter."
  - `P` shows "Type N to move for good and press enter."
  - `k` shows "Type N to copy and press enter."
- The status-bar hint and the wrong-count error use the same verb.
- The verb comes from `CopyAction::verb` (`crates/tui/src/copy_flow/screen.rs`). The prompt,
  the hint and the error all read it, so they cannot drift apart.
- The typed count is still the gate (ADR-0020). Only the wording changes.

## Consequences

- A user who types the count can see the action being confirmed on the same line.
- The status bar may be longer. Item 17 (ADR-0027) already covers a narrow window.
- User docs (`docs/user/move.md`, `docs/user/keys.md`) describe the named action.

## Alternatives considered

- "Type N to move" for both `m` and `P`. Rejected: it hides the difference between archiving
  and deleting for good, which is the choice that cannot be undone.
- Name the effect as well, for example "(originals go to the Bin)". Rejected for now: it
  makes the prompt longer on a narrow window, and ADR-0027 keeps the bar to one line.

## Verification

- `the_confirm_prompt_names_the_chosen_action` (`crates/tui/src/render/tests/copy_tests/copy_screen_tests.rs`)
  renders the prompt for all three actions.
- `the_count_is_asked_for_only_after_an_action_is_chosen` (`status_tests.rs`) checks the hint
  for `k` and `P`.
- `a_wrong_count_names_the_chosen_action` (`crates/tui/src/copy_flow/tests/flow_tests.rs`)
  checks the error after `P`.
- Checked on screen 2026-12-20 (reported by the user).

## History

- 2026-12-20: decided by the user. Answers `docs/OPEN-QUESTIONS.md`, question 16 and the open point in
  ADR-0027.
