# anyterm: open questions

Each question has a number that code comments refer to. The status of each is kept here.
The decision, where one was made, is in the record named.

| # | Question | Status | Record |
|---|---|---|---|
| 1 | Does the API keep object IDs on copy? | Answered: new ids; the link rules rewrite them | ADR-0011 |
| 2 | How are file and media blobs exposed? | Answered: download and re-upload | ADR-0013 |
| 3 | Does the Bin belong to a space, and should trashed objects move? | Answered: one Bin per space; Bin objects are never moved | ADR-0007 |
| 4 | How are relations stored? | Answered: object ids in object-valued properties; body links as `link` blocks | ADR-0012 |
| 5 | Can types and properties be created in the target? | Answered and closed (2026-12-07) | ADR-0010 |
| 6 | Step 4 confirm: what is typed? | Decided: the number of objects, not the target name | ADR-0020 |
| 7 | Rollback | Decided: no rollback hint; rollback is not built | ADR-0019 |
| 8 | Review drop total | Decided: Bin links are counted apart | ADR-0007, 0008 |
| 9 | Reference in the planner and review | Decided: a final rule for where a Reference is allowed | ADR-0009 |
| 10 | Verify timing | Decided: once, after all copies and rewrites | ADR-0018 |
| 11 | Unfinished copies on the next run | Decided and built: recovery | ADR-0016 |
| 12 | A template pulled in as a dependency | Decided: no default; answered before the run | ADR-0014, 0015 |
| 13 | Does verify check values and body? | Decided and built: it does, exactly; body with mentions is not compared | ADR-0018 |
| 14 | Advanced ID view | Decided: dropped; no such view exists | ADR-0027 |
| 15 | Ctrl+Q inside modal screens | Decided 2026-12-20: it does nothing inside a modal; quit is on the main list only | ADR-0029 |
| 16 | Copy screen confirm names the action | Decided 2026-12-20: the prompt says "move", "move for good" or "copy" | ADR-0030 |
| 17 | Status bar layout | Decided 2026-12-12; narrow window decided 2026-12-20: the count stays, the actions shorten (ADR-0032) | ADR-0027, 0032 |

When a question is answered, add a record, set this row to its outcome, and link the record.
Do not renumber the rows.
