# ADR-0015: Template reuse, duplicates and differences

- Status: Accepted
- Date: 2026-12-09 (matching rules, diff layout); 2026-12-17 (duplicate rule and the separate default dialog); 2026-12-18 (identical templates are reused, not moved)
- Deciders: user
- Design sections: 7 (step 2)
- Open questions: 12
- Supersedes: the diff-only rule of 2026-12-09 for identical templates

## Context

A source template may already exist in the target. Copying it again would create two
templates with the same content, and the next move would copy a third. A template with the
same name but different content must not be overwritten or copied silently.

## Decision

- **Identical template.** A source template is identical to a target template when it has
  the same name, the same type (`template_for`), the same property values and the same
  content (blocks), with trailing spaces ignored. Properties the move does not copy (such
  as `added_date` and `target_object_type`) do not stop a match. The match is exact: there
  is no similarity threshold.
- An identical template is **reused, not moved**. `anyterm_core::plan::plan_with_reuse`
  lists it in `Plan::reused` with the target's template. It has no review row and is not
  in the move count. It stays in `to_move`, so the copy reuses the target's template, and no
  second template is made. The source's delete still covers it. The move setup runs the
  check (`Cmd::MatchTemplates`); a failed check leaves the templates undecided with a
  notice. An identical template is not asked about and shows no difference.
- **Same name, different content.** A target template with the same name and type but
  different content or property values is shown with a diff (modal, reusing `tui::diff`).
  The user picks Move (copy the source template as a new one, `m`) or Drop (copy the object
  without its template link, `d`). Enter does nothing, so the user must press `m` or `d`.
  Unchanged lines collapse to a count. The template's name is shown, not its id, which goes
  only to the log.
- **Duplicate rule.** A template is a duplicate of a target template when it has the same
  name, type and content (blocks and property values). A duplicate is reused and never
  copied again. This is the check that prevents creating the same template twice.
- **No template question on the copy screen** for an absent or identical template. The copy
  screen asks about a same-name template with other content, and about a default that would
  be replaced (ADR-0014).
- The template's own property values are part of its content. A template that sets a value
  (for example a checkbox) passes that value to its copy, so the copy carries the same value.

## Consequences

- Re-running a move does not create a second template.
- A template with a changed body in the target is a decision for the user, not a silent
  overwrite.

## Alternatives considered

- A similarity threshold for "mostly the same". Rejected by the user on 2026-12-09: the
  content must match exactly.
- Silently replacing a target template. Rejected: it changes data the user may depend on.

## Verification

- `crates/move/src/exec/template_copy.rs`; `identical_template` tests; live:
  `live_templates.rs` (ignored).
- TUI: `crates/tui/src/copy_flow/tests/template_tests.rs`.
