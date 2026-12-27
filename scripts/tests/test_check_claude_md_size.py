"""Tests for scripts/checks/check_claude_md_size.py (run with: python -I -m unittest discover -s scripts/tests)."""

import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "checks"))
import check_claude_md_size as check  # noqa: E402


def write_all(root, lines_by_path):
    for rel, lines in lines_by_path.items():
        path = os.path.join(root, *rel.split("/"))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write("line\n" * lines)


def every_file_at(lines):
    return {rel: lines for rel, _ in check.expected_files()}


class SizeLimits(unittest.TestCase):
    def test_files_within_their_limits_pass(self):
        with tempfile.TemporaryDirectory() as root:
            write_all(root, every_file_at(10))
            self.assertEqual(check.problems(root), [])

    def test_a_file_over_its_limit_is_a_problem(self):
        with tempfile.TemporaryDirectory() as root:
            files = every_file_at(10)
            files["crates/tui/CLAUDE.md"] = check.CRATE_LIMIT + 1
            write_all(root, files)
            found = check.problems(root)
            self.assertEqual(len(found), 1)
            self.assertIn("crates/tui/CLAUDE.md", found[0])
            self.assertIn(str(check.CRATE_LIMIT), found[0])

    def test_the_root_has_its_own_limit(self):
        with tempfile.TemporaryDirectory() as root:
            files = every_file_at(10)
            files["CLAUDE.md"] = check.ROOT_LIMIT + 1
            write_all(root, files)
            found = check.problems(root)
            self.assertEqual(len(found), 1)
            self.assertIn("CLAUDE.md has", found[0])

    def test_a_missing_crate_file_is_a_problem(self):
        with tempfile.TemporaryDirectory() as root:
            files = every_file_at(10)
            del files["crates/cli/CLAUDE.md"]
            write_all(root, files)
            found = check.problems(root)
            self.assertEqual(found, ["crates/cli/CLAUDE.md is missing"])

    def test_the_binary_needs_a_file_too(self):
        with tempfile.TemporaryDirectory() as root:
            files = every_file_at(10)
            del files["bin/anyherd/CLAUDE.md"]
            write_all(root, files)
            self.assertEqual(check.problems(root), ["bin/anyherd/CLAUDE.md is missing"])


if __name__ == "__main__":
    unittest.main()
