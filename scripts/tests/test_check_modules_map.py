"""Tests for scripts/checks/check_modules_map.py (run with: python -I -m unittest discover -s scripts/tests)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from repo_paths import CHECKS  # noqa: E402

sys.path.insert(0, str(CHECKS))
import check_modules_map as check  # noqa: E402


class MapFiles(unittest.TestCase):
    def test_the_overview_is_read_first(self):
        self.assertEqual(check.map_files()[0], check.MAP)

    def test_every_crate_and_the_binary_have_their_map_read(self):
        folders = {Path(path).parent.name for path in check.map_files()[1:]}
        self.assertTrue({"core", "backend", "move", "cli", "tui", "anyherd"} <= folders)

    def test_a_crate_map_resolves_its_paths_against_its_crate(self):
        tokens, _ = check.read_maps()
        self.assertIn("crates/tui/src/update/keys.rs", tokens)


class Uniqueness(unittest.TestCase):
    def test_a_path_named_in_two_rows_is_reported_once(self):
        self.assertEqual(check.repeated(["a.rs", "b.rs", "a.rs", "a.rs"]), ["a.rs"])

    def test_distinct_paths_are_not_reported(self):
        self.assertEqual(check.repeated(["a.rs", "b.rs"]), [])

    def test_no_map_names_a_path_in_two_rows(self):
        self.assertEqual(check.repeated_rows(), [])


if __name__ == "__main__":
    unittest.main()
