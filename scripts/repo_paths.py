"""The repository folders the scripts and their tests refer to, named once.

A folder that moves is changed here and nowhere else. Each script or test puts this file's
folder (scripts/) on sys.path before importing it, because the tools run with python -I,
which leaves the script's own folder off the path.
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCRIPTS = ROOT / "scripts"
CHECKS = SCRIPTS / "checks"
LIVE = SCRIPTS / "live"
ROADMAP_FOLDER = SCRIPTS / "roadmap"
AGENTS_FOLDER = SCRIPTS / "agents"
