# ADR-0005: Filter language

- Status: Accepted
- Date: not recorded for section 4; the M2 decisions were made while building M2
- Deciders: user
- Design sections: 4, 5
- Milestones: [M2](../ROADMAP.md#milestones)
- Supersedes: none

## Context

The same filter text drives the TUI filter bar and `anyterm list --filter`. It must
be parsed without IO and must tell the user what is wrong with a term.

## Decision

- Terms are separated by spaces and ANDed. Unknown keys are errors, shown in the
  filter bar.
- Operators: `key:value` is a substring match; `key=value` an exact match; `-key:value`
  is a negation.
- Values with spaces are quoted: `name:"road map"`. A bare word with no key is an error.
- `name` and `space` match case-insensitively. `:` is a substring; `=` is the whole value.
  They are checked on the loaded list.
- `type` is sent to the server as a type key. Matching is ranked: an exact key wins,
  then an exact name, then, for `type:` only, a substring of key or name. `type=`
  never uses substrings. Unknown values are errors, and so are ambiguous names. `type=<key>`
  always resolves. At most one type term, and it cannot be negated. It needs the
  types to be loaded.
- `tag` and `status` parse, but the bar rejects them until the API location of that
  data is confirmed (`docs/API-NOTES.md`).
- `archived` is a flag: it shows the Bin (a search with `is_archived=true`).
  `-archived` is accepted and changes nothing. `archived` cannot be combined with a
  type term yet; the bar says so (`FilterError::BinWithType`).
- The selection is always a subset of the visible objects. A filter that hides a
  selected object, a type change or a space change drops it. Bulk actions never act
  on hidden objects.
- Enter applies the bar, and Esc discards the draft. A rejected filter keeps the bar
  open with the error.
- In the Types pane, `space` writes `type=<key>` into the bar, and `F` clears it. The
  old single type slot is gone.
- `anyterm list [--filter <FILTER>]` uses the same filter. It lists every space, one
  tab-separated line per object (space, id, name). A type term is resolved in each
  space, and a space without that type is skipped. If no space has the type, the
  command fails.
- The parser is in `anyterm_core::filter` and is covered by table tests.

## Consequences

- Adding a key means changing the parser, the matcher and the bar's error text
  together.
- `tag` and `status` need an API spike before they can be accepted.

## Alternatives considered

- A query language with boolean groups. Not needed for the current use.

## Verification

- Table tests in `crates/core/src/filter/`. Bar behaviour in `crates/tui/src/update/tests/`.
