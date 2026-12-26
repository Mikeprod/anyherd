"""Tests for scripts/checks/check_app_version.py (run with: python -I -m unittest discover -s scripts/tests)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "checks"))
import check_app_version as check  # noqa: E402


class LiveItemsNeedAppVersion(unittest.TestCase):
    def test_a_dated_live_section_without_a_version_is_a_problem(self):
        notes = "## Rate limit, live (2026-12-24)\n\n- A result.\n"
        self.assertEqual(len(check.notes_problems(notes)), 1)

    def test_a_dated_live_section_naming_the_app_version_passes(self):
        notes = "## Rate limit, live (2026-12-24)\n\nOn app 0.58.0, build 2026-12-16, no 429.\n"
        self.assertEqual(check.notes_problems(notes), [])

    def test_the_file_version_of_anytype_exe_also_counts(self):
        notes = "## Run, live (2026-12-24)\n\nAnytype.exe file version 0.58.0.0.\n"
        self.assertEqual(check.notes_problems(notes), [])

    def test_items_dated_before_the_cutoff_are_not_checked(self):
        notes = "## Rate limit, live (2026-12-19)\n\n- A result with no version.\n"
        self.assertEqual(check.notes_problems(notes), [])

    def test_a_dated_live_bullet_needs_its_own_version(self):
        notes = (
            "## Runs\n\n"
            "- **Re-run, 2026-12-24** (`live_rate_limit.rs`, app as above): no 429.\n"
            "- **Re-run, 2026-12-24** (`live_rate_limit.rs`, app 0.58.0): no 429.\n"
        )
        problems = check.notes_problems(notes)
        self.assertEqual(len(problems), 1)
        self.assertIn("line 3", problems[0])

    def test_a_dated_bullet_that_is_not_live_is_not_checked(self):
        notes = "## Spec checks\n\n- **2026-12-24:** spec re-read, unchanged.\n"
        self.assertEqual(check.notes_problems(notes), [])

    def test_a_continuation_line_belongs_to_its_bullet(self):
        notes = (
            "## Runs\n\n"
            "- **Re-run, 2026-12-24** (live): no 429,\n"
            "  on app 0.58.0.\n"
        )
        self.assertEqual(check.notes_problems(notes), [])


class RuleTextIsPresent(unittest.TestCase):
    def test_missing_rule_text_is_reported(self):
        root = Path(__file__).resolve().parent.parent.parent
        self.assertEqual(check.rule_problems(root), [])


if __name__ == "__main__":
    unittest.main()
