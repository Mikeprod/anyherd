# ADR-0037: A confirmed duplicate is always copied

- Status: Accepted
- Date: 2026-12-20 (decided); the code and tests were merged with the file reuse work
- Deciders: user
- Design sections: 7 (step 4), 12
- Supersedes: none. Amends the copy rule of ADR-0011 for duplicates confirmed with `c`

## Context

The copy screen lists a moved object as a duplicate when the target holds an object with
its name and type that is not equal to it. The user answers `c` (copy anyway) or `h` (hold
it out). The run then looked up an equal object in the target before every create
(`existing_copy_for`), and reused it. So a duplicate confirmed with `c` could be reused
instead of copied. The move log of 2026-12-20 shows this: the task listed as a duplicate
and confirmed was logged as `reuse`, and no second object was made. The screen's
"a copy would be a second one" was therefore false for that run.

## Decision

- An object whose copy the user confirmed (`c`) is always created as a new copy, even when
  the target holds an equal object. `exec/copy.rs` `copy_missing` skips `existing_copy_for`
  for the ids in `confirmed`. The run logs `copy`, not `reuse`.
- A moved file with a same-named target file of the same bytes is reused, not uploaded. The
  check `find_target_matches` returns it as a `ReusedFile`; the run logs `reuse` (ADR-0011)
  and the copied objects' links and file blocks point at the target's file. It is not asked
  about, and the copy screen shows it as a yellow row: "<name> (file): held since it already
  exists".
- A moved file with a same-named target file of other bytes is a duplicate, as before. `c`
  uploads it as a new file; `h` holds it out. The comparison says "other bytes than the moved
  file".
- `h` is unchanged: a held-out object is not copied, so no reuse or copy happens for it.
- An object that is not a duplicate is unchanged: an equal object in the target is reused
  and logged as `reuse` (ADR-0011).

## Consequences

- With `c`, a second object with the same name is created, as the copy screen says.
- Anytype returns the existing file's id when the same bytes are uploaded into a space that
  holds them (live probe 2026-12-20, `docs/API-NOTES.md`, "File upload of bytes the space
  already holds"). So a second file with the same bytes cannot be made, which is why same-bytes
  files are reused and never uploaded.
- A `c` on a file with other bytes uploads a new file with its own id.
- A duplicate is listed only when it is not equal to a target object. For a body with
  mentions, the duplicate check cannot tell equal bodies apart before the copies exist, so an
  equal object can still be listed. A `c` on it now creates a copy, which is the answer the
  user gave.

## Alternatives considered

- Keep reusing equal objects even after `c`. Rejected: the screen promises a second copy and
  the user asked for one.
- Stop listing equal objects with mentions as duplicates, by matching them in the check. Not
  done here: the copies they would match do not exist before the run.

## Verification

- Unit tests in `crates/move/src/exec/tests/duplicate_tests.rs`:
  `a_confirmed_duplicate_is_copied_even_when_the_target_holds_an_equal_object`,
  `a_same_name_file_with_the_same_bytes_is_reused_not_a_duplicate`,
  `a_file_with_other_bytes_is_a_duplicate_and_not_reused`,
  `a_run_reuses_a_same_bytes_file_without_asking_or_uploading`,
  `a_confirmed_file_with_other_bytes_is_uploaded`.
- Unit test for the yellow row in `crates/tui/src/render/tests/copy_tests/copy_screen_tests.rs`
  (`a_reused_file_is_a_yellow_held_row`).
- Not run live: a move of a task mentioning a same-bytes file already in the target (expect a
  `reuse` line for the file, no upload, and the copy's links at the target file id), and a `c`
  on a live non-file duplicate.

## History

- 2026-12-20: decided, after the move log of 2026-12-20 showed a confirmed duplicate reused.
