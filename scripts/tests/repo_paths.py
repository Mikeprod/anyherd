"""The folders the script tests refer to, named once.

A folder that moves is changed here and nowhere else. Each test file puts this folder on
sys.path before importing it, because test_probe_anytype.py runs with python -I, which
leaves the script's own folder off the path.
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPTS = ROOT / "scripts"
CHECKS = SCRIPTS / "checks"
LIVE = SCRIPTS / "live"
ROADMAP_FOLDER = SCRIPTS / "roadmap"
AGENTS_FOLDER = SCRIPTS / "agents"
