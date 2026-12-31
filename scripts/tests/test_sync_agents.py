"""Tests for scripts/agents/sync_agents.py (run with: python -I -m unittest discover -s scripts/tests)."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from repo_paths import AGENTS_FOLDER  # noqa: E402

sys.path.insert(0, str(AGENTS_FOLDER))
import sync_agents as sync  # noqa: E402

AGENT = "---\nname: demo\ndescription: A demo.\n---\n\nBody.\n"


class FrontmatterName(unittest.TestCase):
    def test_reads_the_name_in_the_leading_block(self):
        self.assertEqual(sync.frontmatter_name(AGENT), "demo")

    def test_a_file_without_frontmatter_has_no_name(self):
        self.assertIsNone(sync.frontmatter_name("# No frontmatter\n"))

    def test_a_name_after_the_block_is_not_read(self):
        self.assertIsNone(sync.frontmatter_name("---\ndescription: x\n---\nname: late\n"))


class CopiesFollowTheFolders(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        root = Path(self._tmp.name)
        self._saved = (sync.ROOT, sync.AGENTS_DIR, sync.COPY_DIR)
        sync.ROOT = root
        sync.AGENTS_DIR = root / "agents"
        sync.COPY_DIR = root / ".claude" / "agents"
        folder = sync.AGENTS_DIR / "demo"
        folder.mkdir(parents=True)
        (folder / "agent.md").write_text(AGENT, encoding="utf-8")
        (folder / "CONTEXT.md").write_text("# demo\n", encoding="utf-8")

    def tearDown(self):
        sync.ROOT, sync.AGENTS_DIR, sync.COPY_DIR = self._saved
        self._tmp.cleanup()

    def test_a_missing_copy_is_reported_then_written(self):
        names = sync.agent_names()
        self.assertEqual(names, ["demo"])
        self.assertEqual(len(sync.check(names)), 1)
        sync.write(names)
        self.assertEqual(sync.check(names), [])

    def test_an_edited_folder_makes_the_copy_stale(self):
        names = sync.agent_names()
        sync.write(names)
        (sync.AGENTS_DIR / "demo" / "agent.md").write_text(AGENT + "More.\n", encoding="utf-8")
        self.assertTrue(any("stale" in d for d in sync.check(names)))

    def test_a_copy_without_a_folder_is_stray_and_removed_on_write(self):
        names = sync.agent_names()
        sync.write(names)
        stray = sync.COPY_DIR / "gone.md"
        stray.write_text(AGENT, encoding="utf-8")
        self.assertTrue(any("stray" in d for d in sync.check(names)))
        sync.write(names)
        self.assertFalse(stray.exists())

    def test_a_folder_without_a_contract_is_a_problem(self):
        (sync.AGENTS_DIR / "demo" / "CONTEXT.md").unlink()
        self.assertEqual(len(sync.problems(sync.agent_names())), 1)

    def test_a_name_that_does_not_match_the_folder_is_a_problem(self):
        (sync.AGENTS_DIR / "demo" / "agent.md").write_text(AGENT.replace("name: demo", "name: other"), encoding="utf-8")
        self.assertEqual(len(sync.problems(sync.agent_names())), 1)


if __name__ == "__main__":
    unittest.main()
