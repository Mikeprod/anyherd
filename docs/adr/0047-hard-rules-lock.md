# ADR-0047: The hard rules are locked, and a change to one is an explicit update

- Status: Accepted
- Date: 2026-12-26
- Deciders: user
- Design sections: 10
- Supersedes: none

## Context

The agents cite the hard rules in `CLAUDE.md` by number and title (ADR-0045 split the files).
Nothing stopped a rule from being reworded: the citation check compares a title only, so a rule
whose wording changed while its title stayed the same passed every check. A rule's wording
decides what the agents and the developers must do, so a change to it should be seen and
accepted on purpose.

## Decision

- `docs/hard-rules.lock.json` holds, for each hard rule in `CLAUDE.md`, its number, its title and
  a SHA-256 of its exact wording (whitespace runs collapsed, nothing else changed).
- `scripts/checks/check_agent_rules.py` fails when a rule differs from the lock, a rule has no
  entry, or the lock lists a rule that no longer exists. The message names the agent prompts that
  cite or mention the rule, and the command that accepts the change.
- `python -I scripts/checks/check_agent_rules.py --update` rewrites the lock from `CLAUDE.md`. It
  is the only way the lock changes. The author runs it after checking the prompts that cite the
  rule, and the lock diff is reviewed with the `CLAUDE.md` change.
- The check also covers number-only mentions in the agent prompts: "hard rule N" and "hard rules N
  to M" must name rules that exist.
- The check is part of `scripts/check.sh` and `scripts/check.ps1`, so CI runs it on every pull
  request (ADR-0046).

## Consequences

- A reworded rule cannot pass CI without a lock change, and the lock change is visible in review.
- The check does not know who approved a change. Anyone can run `--update`. The protection is the
  review of the lock diff, the same as for any other change.
- The check does not compare the rest of an agent prompt with `CLAUDE.md`. A prompt that restates a
  rule in its own words is not checked, so agent prompts should cite rules rather than copy them.
- A new hard rule needs a lock entry in the same change, or the check fails.

## Alternatives considered

- Compare each rule with the text in every agent prompt. Rejected: the prompts paraphrase the rules
  for their checks, so exact matches would fail on wording that is correct.
- Compare titles only, as before. Rejected: that is how a reworded rule passed unnoticed.
- Move the rules into a generated file that the agents include. Rejected: the rules must stay in
  `CLAUDE.md`, which every session loads, and a generated copy would be a second home for them.

## Verification

- `scripts/tests/test_check_agent_rules.py` covers the citations, the mentions, the lock comparison
  and the round trip through a lock file.
- `scripts/check.sh` passes with the lock for the rules as they stand on this change.
