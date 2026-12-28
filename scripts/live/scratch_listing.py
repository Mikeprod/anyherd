"""Lists the objects, types and files in the two scratch spaces, and flags the
names the live tests create.

Read-only. It writes a JSON report and prints what it found. It never deletes.

    python -I scripts/live/scratch_listing.py [report.json]

Load the live environment first (docs/LIVE-TESTS.md), so the two scratch space ids
and the key are set. Only those two spaces are read (CLAUDE.md rule 1).
"""

import json
import os
import re
import sys
import urllib.request


def load_spaces():
    """The two scratch spaces as {id: name}, from the live environment."""
    source = os.environ.get("ANYHERD_TEST_SPACE")
    target = os.environ.get("ANYHERD_TARGET_SPACE")
    if not source or not target:
        sys.exit("Load the live environment first: . ./scripts/live-env.sh")
    return {
        source: os.environ.get("ANYHERD_TEST_SPACE_NAME", "anyherd-test-source"),
        target: os.environ.get("ANYHERD_TARGET_SPACE_NAME", "anyherd-test-target"),
    }


BASE = os.environ.get("ANYHERD_URL", "http://127.0.0.1:31009").rstrip("/")
SPACES = load_spaces()


def _api_key():
    """The key from ANYHERD_API_KEY, or else from the key file. The file is read only when needed."""
    env_key = os.environ.get("ANYHERD_API_KEY")
    if env_key:
        return env_key
    with open(os.path.expanduser("~/.config/anyherd/key"), encoding="utf-8") as handle:
        return handle.read().strip()


KEY = _api_key()
HEADERS = {"Authorization": "Bearer " + KEY, "Anytype-Version": "2025-11-08"}

# Names the live tests create. Anything else is reported and left alone.
TEST_NAME = re.compile(
    r"^(move-live|mention-live|move-live-dup|move-live-reuse|Manual move - |"
    r"copy flow probe$|tui m3 probe|move-test-)"
)


def call(method, path):
    req = urllib.request.Request(BASE + path, method=method, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=20) as resp:
        return resp.status, resp.read().decode("utf-8")


def _paged(method, path, body=None):
    items, offset = [], 0
    while True:
        sep = "&" if "?" in path else "?"
        data = None if body is None else json.dumps(body).encode()
        headers = dict(HEADERS, **({"Content-Type": "application/json"} if body is not None else {}))
        req = urllib.request.Request(
            f"{BASE}{path}{sep}limit=100&offset={offset}", data=data, method=method, headers=headers
        )
        with urllib.request.urlopen(req, timeout=30) as resp:
            page = json.loads(resp.read().decode("utf-8"))
        items += page.get("data", [])
        if not page.get("has_more") or not page.get("data"):
            return items
        offset += len(page["data"])


def list_all(space):
    """Every active object. The /objects list leaves out file objects, so each
    type in the space is also searched by its type key, and the results merged."""
    seen = {o["id"]: o for o in _paged("GET", f"/v2/spaces/{space}/objects")}
    type_keys = [t["key"] for t in _paged("GET", f"/v2/spaces/{space}/types")]
    for key in type_keys:
        body = {"filters": [{"property": "type", "condition": "equal", "value": key}]}
        for o in _paged("POST", f"/v2/spaces/{space}/search", body):
            seen.setdefault(o["id"], o)
    return list(seen.values())


def main(out_path):
    report = {}
    for space, label in SPACES.items():
        objs = list_all(space)
        report[space] = {
            "label": label,
            "matched": [
                (o["id"], o.get("name", ""), o.get("type", "")) for o in objs if TEST_NAME.search(o.get("name", ""))
            ],
            "unmatched": [
                (o["id"], o.get("name", ""), o.get("type", "")) for o in objs if not TEST_NAME.search(o.get("name", ""))
            ],
        }
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump(report, f, ensure_ascii=False, indent=1)
    for space, r in report.items():
        print(f"{r['label']} ({space}): matched {len(r['matched'])}, unmatched {len(r['unmatched'])}")
        for oid, name, typ in r["unmatched"]:
            print("  UNMATCHED:", typ, "|", name, "|", oid)
    print("report:", out_path)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "scratch_report.json")
