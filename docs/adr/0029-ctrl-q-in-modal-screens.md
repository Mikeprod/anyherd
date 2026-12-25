# ADR-0029: Ctrl+Q inside modal screens does not quit

- Status: Accepted
- Date: 2026-12-20
- Deciders: user
- Design sections: 5
- Open questions: 15
- Supersedes: none

## Context

ADR-0027 makes Ctrl+Q the only quit key and says it works on the main list. It left open
what Ctrl+Q does inside a modal screen (help, copy, approval, bulk edit, Bin, log viewer,
filter bar, profile picker, move review). Ending the session from inside a dialog would
lose the state of that dialog, so the question needed an answer.

## Decision

- Ctrl+Q quits only from the main list. Inside any modal screen it does nothing: the key is
  handled by the modal, which ignores it, and the session stays open.
- In the filter bar, Ctrl+Q does not type a `q` into the draft.
- The user must close the modal (`esc` or the screen's own close key) and then press
  Ctrl+Q on the main list to quit.

## Consequences

- The behaviour is unchanged from the code before this record. This record makes it the rule.
- A stray Ctrl+Q while a dialog is open cannot end the session.
- Tests: `ctrl_q_does_not_quit_inside_a_modal` in `crates/tui/src/update/tests/keys_tests.rs`
  covers the help overlay and the filter bar. `ctrl_q_quits_and_ctrl_c_does_not` and
  `ctrl_q_quits_with_caps_lock_on` cover the list.
- The user docs (`docs/user/tui.md`, "Quitting") already say that other screens do nothing.

## Alternatives considered

- Ctrl+Q quits from every screen. Rejected: it would end the session while a move review or
  copy screen is open, with the run not yet decided.
- Ctrl+Q closes the open modal first, then quits on a second press. Rejected: it adds a
  second meaning to a key that ADR-0027 keeps to one job.

## Verification

Unit tests above, run with `cargo test -p anyterm-tui`. The screen check (press Ctrl+Q in the
help overlay and the filter bar, and confirm the app stays open) was confirmed by hand on
2026-12-20; see `docs/ROADMAP.md`.

## History

- 2026-12-20: decided by the user. Answers `docs/OPEN-QUESTIONS.md`, question 15 and the open point in
  ADR-0027.
