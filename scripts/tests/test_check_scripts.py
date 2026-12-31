"""Check that scripts/check.sh and scripts/check.ps1 run the same steps in the same order.

Run with: python -I -m unittest discover -s scripts/tests
"""

import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from repo_paths import SCRIPTS  # noqa: E402

BASH = SCRIPTS / "check.sh"
POWERSHELL = SCRIPTS / "check.ps1"

BASH_STEP = re.compile(r'^step (?:"([^"]+)"|(\S+))')
POWERSHELL_STEP = re.compile(r"^Invoke-Step '([^']+)'")


def bash_steps(text):
    names = []
    for line in text.splitlines():
        match = BASH_STEP.match(line)
        if match:
            names.append(match.group(1) or match.group(2))
    return names


def powershell_steps(text):
    return [m.group(1) for m in map(POWERSHELL_STEP.match, text.splitlines()) if m]


class StepsMatch(unittest.TestCase):
    def test_both_scripts_list_the_same_steps_in_the_same_order(self):
        bash = bash_steps(BASH.read_text(encoding="utf-8"))
        powershell = powershell_steps(POWERSHELL.read_text(encoding="utf-8"))
        self.assertTrue(bash, "no steps found in scripts/check.sh")
        self.assertEqual(bash, powershell)

    def test_step_names_are_unique(self):
        bash = bash_steps(BASH.read_text(encoding="utf-8"))
        self.assertEqual(len(bash), len(set(bash)))


if __name__ == "__main__":
    sys.exit(unittest.main())
