# ADR-0026: Preview timing and the lookup in other spaces

- Status: Accepted
- Date: 2026-12-06 (other-space lookup); 2026-12-15 (preview delay of 300 ms)
- Deciders: user
- Design sections: 5
- Milestones: [M7](../ROADMAP.md#milestones)
- Supersedes: none

## Context

The preview of an object loads its outgoing links, and each link may need a request. Holding
a key to move down a long list must not send a request per row. A link can point at an
object in another space that the user has opened in this session.

## Decision

- **Delay.** The preview loads only after the highlight has rested on an object for 300 ms
  (`DETAIL_DELAY`). Each move emits `Cmd::DelayDetail` with a request number. `Msg::DetailDue`
  starts `Cmd::LoadDetail` only if no later move came. Holding `j` through a list loads one
  preview, not one per row. Each preview makes at least seven API calls, more for each link.
- **Lookup in other spaces.** A link target that the current space answers with 404 is looked
  for in the other spaces the user has opened this session (`state.opened`, set when their
  objects load). The name shows "(in <space>)", or "(not in the spaces opened)". A 410 from
  an opened space means the object was deleted for good, and shows as `(gone)`, as it does in
  the same space.
- **Not cached yet.** Each preview probes again. This is accepted for now. A session cache
  is a later item ([issue 85](https://github.com/Mikeprod/anyherd/issues/85)).
- **Mentions into other spaces** are shown in italics with the space name, so the user sees
  where a link points.

## Consequences

- A preview costs at least seven calls, so the delay matters on a large space.
- The lookup depends on the spaces the user opened. A link into a space never opened shows
  "(not in the spaces opened)".

## Alternatives considered

- Loading the preview immediately. Rejected: a held key floods the API.
- Caching the probe for the session. Deferred, not rejected ([issue 85](https://github.com/Mikeprod/anyherd/issues/85)).

## Verification

- Live: `the_preview_finds_a_mention_in_another_opened_space` (ignored).
- Unit: `crates/tui/src/update/detail.rs` tests.
- Not yet checked on a space of several hundred objects (ROADMAP).
