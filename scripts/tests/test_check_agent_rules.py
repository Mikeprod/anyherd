"""Tests for scripts/checks/check_agent_rules.py (run with: python -I -m unittest discover -s scripts/tests)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from repo_paths import CHECKS  # noqa: E402

sys.path.insert(0, str(CHECKS))
import check_agent_rules as check  # noqa: E402

CLAUDE = """# CLAUDE.md: anyherd

## Read first

- Not a rule.

## Hard rules

1. **Never touch a real space in tests or during development.** Integration tests.
2. **Never delete source objects without a passing verify** in the same run.
3. **Dry run is the default** for every bulk action.

## Conventions

4. Not a hard rule, it is in another section.
"""

RAW = check.raw_rules(CLAUDE)
LOCK = check.lock_for(RAW)
SAFETY = "agents/safety-rules-reviewer/agent.md"


def citation_problems(prompts, lock=LOCK, raw=RAW):
    """The problems other than the required-citation ones, which are tested separately."""
    found = check.problems(raw, prompts, lock)
    return [p for p in found if "does not cite" not in p and "lock" not in p and "changed" not in p]


def lock_problems(raw, lock, prompts=None):
    return check.lock_problems(raw, lock, prompts or {})


class HardRules(unittest.TestCase):
    def test_reads_only_the_hard_rules_section(self):
        self.assertEqual(sorted(RAW), [1, 2, 3])

    def test_the_normalised_text_drops_bold_and_case(self):
        normalised = check.hard_rules(CLAUDE)
        self.assertIn("never touch a real space in tests", normalised[1])
        self.assertNotIn("**", normalised[1])


class Citations(unittest.TestCase):
    def test_a_citation_with_a_phrase_of_its_rule_passes(self):
        prompts = {"agents/x/agent.md": 'See rule 1 "Never touch a real space".'}
        self.assertEqual(citation_problems(prompts), [])

    def test_a_title_that_is_not_in_the_rule_is_a_problem(self):
        prompts = {"agents/x/agent.md": 'See rule 2 "Dry run is the default".'}
        found = citation_problems(prompts)
        self.assertEqual(len(found), 1)
        self.assertIn("rule 2", found[0])

    def test_a_rule_number_that_does_not_exist_is_a_problem(self):
        prompts = {"agents/x/agent.md": 'See rule 9 "Anything".'}
        self.assertIn("not a hard rule", citation_problems(prompts)[0])

    def test_a_rule_in_another_section_does_not_count(self):
        prompts = {"agents/x/agent.md": 'See rule 4 "Not a hard rule".'}
        self.assertEqual(len(citation_problems(prompts)), 1)


class Mentions(unittest.TestCase):
    def test_a_mention_of_an_existing_rule_passes(self):
        prompts = {"agents/x/agent.md": "This is hard rule 2 in CLAUDE.md."}
        self.assertEqual(citation_problems(prompts), [])

    def test_a_mention_of_a_missing_rule_is_a_problem(self):
        prompts = {"agents/x/agent.md": "Hard rule 9 says so."}
        found = check.mention_problems(check.hard_rules(CLAUDE), prompts)
        self.assertEqual(len(found), 1)
        self.assertIn("hard rule 9", found[0])

    def test_a_range_of_rules_counts_each_number(self):
        self.assertEqual(check.mentioned_numbers("hard rules 1 to 3"), {1, 2, 3})
        self.assertEqual(check.mentioned_numbers("hard rule 6"), {6})

    def test_a_range_that_runs_past_the_rules_is_a_problem(self):
        prompts = {"agents/x/agent.md": "hard rules 1 to 5"}
        found = check.mention_problems(check.hard_rules(CLAUDE), prompts)
        self.assertEqual(len(found), 2)


class RequiredCitations(unittest.TestCase):
    def test_the_safety_reviewer_must_cite_each_safety_rule(self):
        found = check.problems(RAW, {SAFETY: "nothing cited here"}, LOCK)
        self.assertEqual(len([f for f in found if "does not cite" in f]), 7)


class Lock(unittest.TestCase):
    def test_a_digest_ignores_whitespace_runs_but_not_case(self):
        self.assertEqual(check.digest("A  b"), check.digest("A b"))
        self.assertNotEqual(check.digest("A b"), check.digest("a b"))

    def test_a_missing_lock_is_a_problem(self):
        found = lock_problems(RAW, None)
        self.assertIn("missing", found[0])

    def test_a_lock_that_matches_passes(self):
        self.assertEqual(lock_problems(RAW, LOCK), [])

    def test_a_changed_rule_names_the_agents_that_cite_it(self):
        changed = dict(RAW)
        changed[3] = "Dry run is the default for every bulk action, with no exception."
        prompts = {"agents/x/agent.md": "hard rule 3"}
        found = lock_problems(changed, LOCK, prompts)
        self.assertEqual(len(found), 1)
        self.assertIn("hard rule 3 changed", found[0])
        self.assertIn("agents/x/agent.md", found[0])
        self.assertIn("--update", found[0])

    def test_a_changed_word_in_the_title_is_a_change(self):
        changed = dict(RAW)
        changed[1] = changed[1].replace("Never", "Do not")
        self.assertEqual(len(lock_problems(changed, LOCK)), 1)

    def test_a_new_rule_that_the_lock_lacks_is_a_problem(self):
        added = dict(RAW)
        added[4] = "**New rule.** Text."
        self.assertIn("not in docs/hard-rules.lock.json", lock_problems(added, LOCK)[0])

    def test_a_lock_entry_for_a_removed_rule_is_a_problem(self):
        removed = {n: t for n, t in RAW.items() if n != 3}
        self.assertIn("no longer has", lock_problems(removed, LOCK)[0])

    def test_the_lock_round_trips_through_a_file(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "lock.json"
            check.write_lock(RAW, path)
            self.assertEqual(check.read_lock(path), LOCK)
            self.assertEqual(lock_problems(RAW, check.read_lock(path)), [])


if __name__ == "__main__":
    unittest.main()
