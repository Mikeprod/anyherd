"""Tests for scripts/roadmap/roadmap_sync.py (run with: python -I scripts/tests/test_roadmap_sync.py).

gh is replaced by a small GitHub in memory. Nothing here reaches the network.
"""

import contextlib
import io
import json
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
from repo_paths import ROADMAP_FOLDER  # noqa: E402

sys.path.insert(0, str(ROADMAP_FOLDER))
import roadmap_sync as sync  # noqa: E402

ROADMAP = json.loads(sync.ITEMS_FILE.read_text(encoding="utf-8"))
ITEM_COUNT = len(ROADMAP["items"])


class FakeGitHub:
    def __init__(self, scopes="repo, project"):
        self.scopes, self.milestones, self.issues, self.project = scopes, [], [], None
        self.writes, self.fail_after = 0, None
        self.auto_add = False  # a project workflow adds each new issue itself

    def gh(self, *args, stdin=None):
        if args[:2] == ("api", "-i"):
            return f"HTTP/2.0 200 OK\nX-Oauth-Scopes: {self.scopes}\n\n{{}}"
        if args[:2] == ("api", "--paginate"):
            return json.dumps([self.milestones])
        if args[:2] == ("issue", "list"):
            return json.dumps(self.issues)
        if args[:2] == ("api", "graphql"):
            payload = json.loads(stdin)
            if not payload["query"].startswith("mutation"):
                return json.dumps({"data": self.query(payload)})
        return self.write(args, stdin)

    def query(self, payload):
        if "projectsV2" in payload["query"]:
            nodes = [self.project] if self.project else []
            return {"repository": {"projectsV2": {"nodes": nodes}, "owner": {"projectsV2": {"nodes": nodes}}}}
        fields = [
            {"id": "F_" + n, "name": n, **({"options": o} if o is not None else {})}
            for n, o in self.project["f"].items()
        ]
        items = [
            {
                "id": f"I{number}",
                "content": {"number": number, "repository": {"nameWithOwner": sync.REPO}},
                "fieldValues": {
                    "nodes": [{}]
                    + [
                        {"date" if n in sync.DATE_FIELDS else "name": v, "field": {"name": n}}
                        for n, v in values.items()
                    ]
                },
            }
            for number, values in self.project["i"].items()
        ]
        return {"node": {"fields": {"nodes": fields}, "items": {"pageInfo": {"hasNextPage": False}, "nodes": items}}}

    def write(self, args, stdin):
        if self.fail_after is not None and self.writes >= self.fail_after:
            raise sync.SyncError("connection lost")
        self.writes += 1
        flags = {args[i]: args[i + 1] for i in range(len(args) - 1) if args[i].startswith("--")}
        if "milestones" in args[3]:
            self.milestones.append(dict(json.loads(stdin), state="open"))
            return json.dumps(self.milestones[-1])
        if args[:2] == ("project", "create"):
            options = [{"id": "s" + n, "name": n} for n in sync.GITHUB_DEFAULT_STATUS]
            self.project = {
                "id": "P",
                "number": 1,
                "title": flags["--title"],
                "closed": False,
                "url": "",
                "f": {"Title": None, "Status": options},
                "i": {},
            }
            return json.dumps({"id": "P", "number": 1, "title": flags["--title"]})
        if args[:2] == ("project", "field-create") and flags["--data-type"] == "DATE":
            self.project["f"][flags["--name"]] = None
        elif args[:2] == ("project", "field-create"):
            names = flags["--single-select-options"].split(",")
            self.project["f"][flags["--name"]] = [{"id": flags["--name"] + n, "name": n} for n in names]
        if args[:2] == ("project", "item-add"):
            number = int(flags["--url"].rsplit("/", 1)[1])
            if number in self.project["i"]:
                raise sync.SyncError(
                    "gh project item-add failed: GraphQL: Content already exists in this project (addProjectV2ItemById)"
                )
            self.project["i"].setdefault(number, {})
            return json.dumps({"id": f"I{number}"})
        if args[:2] == ("issue", "create"):
            flags["--label"] = ",".join(args[i + 1] for i in range(len(args) - 1) if args[i] == "--label")
            return self.create_issue(flags, stdin)
        if args[:2] == ("issue", "edit"):
            nodes = self.issues[int(args[2]) - 1]["blockedBy"]["nodes"]
            nodes += [{"number": int(n)} for n in flags.get("--add-blocked-by", "").split(",") if n]
        if args[:2] == ("api", "graphql"):
            self.mutate(json.loads(stdin)["variables"])
            return '{"data": {}}'
        return ""

    def create_issue(self, flags, body):
        number = len(self.issues) + 1
        titles = [m["title"] for m in self.milestones]
        assert flags.get("--milestone") in titles + [None]
        blocked = [{"number": int(n)} for n in flags.get("--blocked-by", "").split(",") if n]
        self.issues.append(
            {
                "number": number,
                "title": flags["--title"],
                "state": "OPEN",
                "body": body,
                "milestone": {"title": flags["--milestone"]} if "--milestone" in flags else None,
                "parent": {"number": int(flags["--parent"])} if "--parent" in flags else None,
                "blockedBy": {"nodes": blocked},
                "url": f"https://github.com/x/y/issues/{number}",
                "labels": [n for n in flags.get("--label", "").split(",") if n],
                "type": flags.get("--type"),
            }
        )
        if self.auto_add and self.project:
            self.project["i"].setdefault(number, {})
        return self.issues[-1]["url"] + "\n"

    def mutate(self, variables):
        if "options" in variables:
            options = [dict(o, id=o.get("id", "new" + o["name"])) for o in variables["options"]]
            self.project["f"][variables["field"][2:]] = options
            return
        values = self.project["i"][int(variables["item"][1:])]
        for index in range(sum(re.match(r"f\d", key) is not None for key in variables)):
            name = variables[f"f{index}"][2:]
            if name in sync.DATE_FIELDS:
                values[name] = variables[f"o{index}"]
                continue
            values[name] = next(o["name"] for o in self.project["f"][name] if o["id"] == variables[f"o{index}"])


def run(github, *argv):
    out = io.StringIO()
    out.reconfigure = lambda **_: None
    with (
        mock.patch.object(sync, "gh", github.gh),
        mock.patch.object(sync.time, "sleep"),
        mock.patch.object(sync.graphql, "__defaults__", (github.gh,)),
        contextlib.redirect_stdout(out),
        contextlib.redirect_stderr(out),
    ):
        code = sync.main(list(argv))
    return code, out.getvalue()


class RoadmapSync(unittest.TestCase):
    def test_the_roadmap_file_has_no_mistakes(self):
        self.assertEqual(sync.roadmap_problems(ROADMAP), [])

    def test_every_item_without_sub_issues_is_small_or_medium(self):
        parents = {item["parent"] for item in ROADMAP["items"] if "parent" in item}
        for item in ROADMAP["items"]:
            allowed = (None,) if item["key"] in parents else ("Small", "Medium")
            self.assertIn(item.get("size"), allowed, item["key"])

    def test_the_forecast_does_one_item_at_a_time_after_its_blockers(self):
        order = sync.work_order(ROADMAP)
        dates = sync.forecast(ROADMAP)
        self.assertEqual(
            {item["key"] for item in order}, {i["key"] for i in ROADMAP["items"] if i["release"] and "size" in i}
        )
        spans = [dates[item["key"]] for item in order]
        self.assertTrue(all(before[1] < after[0] for before, after in zip(spans, spans[1:], strict=False)))
        releases = [release["version"] for release in ROADMAP["releases"]]
        places = [releases.index(item["release"]) for item in order]
        self.assertEqual(places, sorted(places))
        for item in ROADMAP["items"]:
            for other in item.get("blocked_by", []):
                self.assertLess(dates[other][1], dates[item["key"]][0], item["key"])

    def test_every_item_with_a_release_has_the_dates_of_its_forecast_or_its_own(self):
        for item in ROADMAP["items"]:
            self.assertEqual("start" in item and "target" in item, item["release"] is not None, item["key"])
            self.assertLessEqual(item.get("start", ""), item.get("target", ""), item["key"])

    def test_new_dates_change_nothing_else_in_the_items_file(self):
        text = sync.ITEMS_FILE.read_text(encoding="utf-8")
        moved = sync.with_dates(text, {"undo-move": ("2030-01-01", "2030-01-02")})
        items = {item["key"]: item for item in json.loads(moved)["items"]}
        self.assertEqual((items["undo-move"]["start"], items["undo-move"]["target"]), ("2030-01-01", "2030-01-02"))
        self.assertNotIn("start", items["restore"])
        self.assertEqual(sync.with_dates(moved, {}), sync.with_dates(text, {}))

    def test_reschedule_changes_only_the_dates(self):
        copy = Path(tempfile.mkdtemp()) / "items.json"
        copy.write_text(sync.ITEMS_FILE.read_text(encoding="utf-8"), encoding="utf-8")
        patch = mock.patch.object(sync, "ITEMS_FILE", copy)
        patch.start()
        self.addCleanup(patch.stop)
        self.addCleanup(shutil.rmtree, copy.parent)
        run(FakeGitHub(), "--apply", "--reschedule")
        github = FakeGitHub()
        run(github, "--apply")
        github.project["i"][1].update({"Start date": "2030-01-01", "Status": "In progress"})
        writes = github.writes
        run(github, "--apply")
        self.assertEqual((github.writes, github.project["i"][1]["Start date"]), (writes, "2030-01-01"))
        run(github, "--apply", "--reschedule")
        self.assertEqual(github.writes, writes + 1)
        self.assertNotEqual(github.project["i"][1]["Start date"], "2030-01-01")
        self.assertEqual(github.project["i"][1]["Status"], "In progress")

    def test_the_default_is_a_dry_run_that_writes_nothing(self):
        for argv in ([], ["--dry-run"], ["--relink"], ["--release", "0.3"]):
            github = FakeGitHub()
            code, out = run(github, *argv)
            self.assertEqual((code, github.writes), (0, 0))
            self.assertIn("nothing was changed", out)

    def test_apply_without_the_project_scope_writes_nothing(self):
        github = FakeGitHub(scopes="repo, read:org")
        code, out = run(github, "--apply")
        self.assertEqual((code, github.writes), (1, 0))
        self.assertIn("gh auth refresh -s project", out)

    def test_a_dry_run_without_the_scope_says_projects_were_not_read(self):
        self.assertIn("NOT READ", run(FakeGitHub(scopes="repo"))[1])

    def test_apply_creates_everything_and_a_second_run_does_nothing(self):
        github = FakeGitHub()
        code, out = run(github, "--apply")
        self.assertEqual(code, 0, out)
        self.assertEqual((len(github.milestones), len(github.issues)), (10, ITEM_COUNT))
        self.assertEqual([o["name"] for o in github.project["f"]["Status"]], ROADMAP["fields"]["Status"])
        self.assertEqual(github.project["f"]["Status"][-1]["id"], "sDone")
        self.assertTrue(all("Status" in values for values in github.project["i"].values()))
        writes = github.writes
        code, out = run(github, "--apply", "--relink")
        self.assertEqual((code, github.writes), (0, writes))
        self.assertIn("nothing to do", out)

    def test_a_run_that_breaks_at_any_write_can_be_finished_without_duplicates(self):
        for stop in range(0, 260, 13):
            github = FakeGitHub()
            github.fail_after = stop
            self.assertEqual(run(github, "--apply")[0], 1)
            github.fail_after = None
            code, out = run(github, "--apply")
            self.assertEqual(code, 0, out)
            self.assertEqual((len(github.milestones), len(github.issues)), (10, ITEM_COUNT))
            self.assertEqual(len(github.project["i"]), ITEM_COUNT)

    def test_an_issue_that_the_project_already_has_is_found_not_added_again(self):
        github = FakeGitHub()
        github.auto_add = True
        code, out = run(github, "--apply")
        self.assertEqual(code, 0, out)
        self.assertEqual((len(github.issues), len(github.project["i"])), (ITEM_COUNT, ITEM_COUNT))
        self.assertTrue(all("Status" in values for values in github.project["i"].values()))

    def test_edits_made_on_github_are_kept(self):
        github = FakeGitHub()
        run(github, "--apply")
        github.issues[0].update(title="Renamed", milestone={"title": "0.4 Safety net"})
        github.issues[1]["state"] = "CLOSED"
        github.project["i"][3]["Status"] = "In progress"
        github.milestones[0]["title"] = "0.3 Firm ground"
        writes = github.writes
        self.assertEqual(run(github, "--apply")[0], 0)
        self.assertEqual(github.writes, writes)

    def questions_roadmap(self, numbers):
        """Point the items file at a copy whose first item is blocked by these issues."""
        roadmap = json.loads(json.dumps(ROADMAP))
        for item in roadmap["items"]:
            item.pop("blocked_by_issues", None)
        roadmap["items"][0]["blocked_by_issues"] = numbers
        copy = Path(tempfile.mkdtemp()) / "items.json"
        copy.write_text(json.dumps(roadmap), encoding="utf-8")
        patch = mock.patch.object(sync, "ITEMS_FILE", copy)
        patch.start()
        self.addCleanup(patch.stop)
        self.addCleanup(shutil.rmtree, copy.parent)
        return roadmap["items"][0]["title"]

    def test_open_questions_block_a_new_issue_and_closed_ones_do_not(self):
        github = FakeGitHub()
        for title in ("Q1: Open", "Q2: Closed", "Q3: Open"):
            github.create_issue({"--title": title}, "")
        github.issues[1]["state"] = "CLOSED"
        title = self.questions_roadmap([1, 2, 3])
        code, out = run(github, "--apply")
        self.assertEqual(code, 0, out)
        issue = next(issue for issue in github.issues if issue["title"] == title)
        self.assertEqual([node["number"] for node in issue["blockedBy"]["nodes"]], [1, 3])
        self.assertIn("nothing to do", run(github, "--relink")[1])

    def test_relink_adds_only_the_missing_question(self):
        github = FakeGitHub()
        for title in ("Q1: Open", "Q2: Open"):
            github.create_issue({"--title": title}, "")
        title = self.questions_roadmap([1])
        run(github, "--apply")
        self.questions_roadmap([1, 2])
        writes = github.writes
        code, out = run(github, "--apply")
        self.assertEqual((code, github.writes), (0, writes))
        self.assertIn('has no "blocked by" #2 (--relink adds it)', out)
        run(github, "--apply", "--relink")
        self.assertEqual(github.writes, writes + 1)
        issue = next(issue for issue in github.issues if issue["title"] == title)
        self.assertEqual([node["number"] for node in issue["blockedBy"]["nodes"]], [1, 2])

    def test_a_question_that_is_not_an_issue_number_is_a_mistake(self):
        roadmap = json.loads(json.dumps(ROADMAP))
        roadmap["items"][0]["blocked_by_issues"] = ["Q18"]
        self.assertIn("takes issue numbers", sync.roadmap_problems(roadmap)[0])

    def test_labels_and_type_are_set_when_the_issue_is_created(self):
        github = FakeGitHub()
        code, out = run(github, "--apply")
        self.assertEqual(code, 0, out)
        issue = next(issue for issue in github.issues if issue["title"] == "Smaller folder structure and CLAUDE.md")
        self.assertEqual((issue["labels"], issue["type"]), (["documentation"], "Task"))
        others = [i for i in github.issues if i is not issue]
        self.assertTrue(all(i["labels"] == [] and i["type"] is None for i in others))

    def test_an_issue_that_exists_keeps_its_labels_and_type(self):
        github = FakeGitHub()
        github.create_issue({"--title": "Smaller folder structure and CLAUDE.md"}, "")
        code, out = run(github, "--apply")
        self.assertEqual(code, 0, out)
        self.assertEqual((github.issues[0]["labels"], github.issues[0]["type"]), ([], None))

    def test_labels_and_type_must_be_names(self):
        roadmap = json.loads(json.dumps(ROADMAP))
        roadmap["items"][0].update(type=["Task"], labels="documentation")
        problems = sync.roadmap_problems(roadmap)
        self.assertEqual(len(problems), 2, problems)

    def test_an_issue_made_by_hand_is_matched_by_title(self):
        github = FakeGitHub()
        github.create_issue({"--title": "undo a move"}, "")
        code, out = run(github, "--apply")
        self.assertEqual((code, len(github.issues)), (0, ITEM_COUNT), out)
        self.assertIn("has no milestone 0.4", out)

    def test_another_linked_project_stops_the_run(self):
        github = FakeGitHub()
        github.project = {"id": "P", "number": 7, "title": "My board", "closed": False, "url": "", "f": {}, "i": {}}
        code, out = run(github, "--apply")
        self.assertEqual((code, github.writes), (1, 0))
        self.assertIn('7 "My board"', out)

    def test_one_release_can_be_done_first_and_the_rest_later(self):
        github = FakeGitHub()
        run(github, "--apply", "--release", "0.3")
        expected = sum(item["release"] == "0.3" for item in ROADMAP["items"])
        self.assertEqual(len(github.issues), expected)
        run(github, "--apply")
        self.assertEqual(len(github.issues), ITEM_COUNT)

    def test_a_version_prefix_does_not_match_a_longer_version(self):
        release = {"version": "0.3", "name": "Solid ground"}
        self.assertIsNone(sync.match_milestone(release, [{"title": "0.3.1 Fixes"}, {"title": "0.30"}]))
        self.assertIsNotNone(sync.match_milestone(release, [{"title": "v0.3"}]))

    def test_extra_status_options_keep_their_ids(self):
        old = [{"id": "1", "name": "Ideas"}, {"id": "2", "name": "done"}]
        merged = sync.merged_options("Status", ROADMAP["fields"]["Status"], old)
        self.assertEqual({o["name"]: o["id"] for o in merged if "id" in o}, {"Ideas": "1", "done": "2"})


if __name__ == "__main__":
    unittest.main()
