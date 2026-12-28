"""Create the roadmap on GitHub: milestones, issues, and a project with its fields.

    python -I scripts/roadmap/roadmap_sync.py                    # dry run: print the plan, write nothing
    python -I scripts/roadmap/roadmap_sync.py --release 0.3      # limit the issues to one release
    python -I scripts/roadmap/roadmap_sync.py --apply            # carry out the plan

The items come from scripts/roadmap/roadmap_items.json. GitHub is the place to edit them after
that, so a second run only adds what is missing:

- An issue is found by the hidden marker in its body, or by its exact title. An issue that
  exists is never edited, and a closed one is never opened or created again.
- "labels" and "type" in an item are set when its issue is created. An issue that exists keeps
  its labels and type as they are on GitHub.
- A project field value is written only where it is empty.
- Each item's "start" and "target" fill the "Start date" and "Target date" fields.
  --reschedule works them out again from "schedule" in the items file: one item at a time, in
  release order, after the items that block it. With --apply it saves them in the items file
  and writes them over the dates of open issues.
- "blocked_by" names other items. "blocked_by_issues" holds the numbers of issues that are not
  items, such as open questions. Only those still open are linked.
- Nothing is deleted. A difference is printed as a note.
- --relink also adds a missing milestone, parent or "blocked by" link to open issues.

Needs the gh command line, signed in. The project part needs one more permission:
    gh auth refresh -s project
"""

import argparse
import datetime
import json
import re
import subprocess
import sys
import time
from pathlib import Path

ITEMS_FILE = Path(__file__).resolve().parent / "roadmap_items.json"
REPO = "Mikeprod/anyherd"
PROJECT_TITLE = "Anyherd roadmap"
ISSUE_LIMIT = 5000
WRITE_PAUSE_SECONDS = 1.0  # GitHub asks for one second between writes.
MARKER = re.compile(r"<!-- roadmap-id: ([a-z0-9-]+) -->")
GITHUB_DEFAULT_STATUS = ["Todo", "In Progress", "Done"]
DATE_FIELDS = ("Start date", "Target date")
OPTION_COLORS = ["GRAY", "YELLOW", "BLUE", "PURPLE", "ORANGE", "GREEN", "PINK", "RED"]


class SyncError(Exception):
    """A problem that stops the run, with a message for the user."""


# --- Pure part: the roadmap file, matching and the plan -------------------------------


def milestone_title(release):
    return f"{release['version']} {release['name']}"


def milestone_description(release):
    return "\n\n".join(part for part in (release["gate"], release["scope"]) if part)


def roadmap_problems(roadmap):
    """Mistakes in the roadmap file: unknown references, field values and duplicates."""
    problems = []
    versions = {release["version"] for release in roadmap["releases"]}
    keys = [item["key"] for item in roadmap["items"]]
    titles = [item["title"].lower() for item in roadmap["items"]]
    for name, values in (("key", keys), ("title", titles)):
        problems += [f"{name} used twice: {v}" for v in sorted(set(values)) if values.count(v) > 1]
    for item in roadmap["items"]:
        if item["release"] is not None and item["release"] not in versions:
            problems.append(f"{item['key']}: unknown release {item['release']}")
        for other in needs(item):
            if other not in keys:
                problems.append(f"{item['key']}: unknown item {other}")
        for number in item.get("blocked_by_issues", []):
            if type(number) is not int:
                problems.append(f"{item['key']}: blocked_by_issues takes issue numbers, not {number!r}")
        if "type" in item and (type(item["type"]) is not str or not item["type"]):
            problems.append(f"{item['key']}: type takes an issue type name, not {item['type']!r}")
        labels = item.get("labels", [])
        if type(labels) is not list or not all(type(label) is str and label for label in labels):
            problems.append(f"{item['key']}: labels takes a list of label names, not {labels!r}")
        for field, value in field_values(item).items():
            if value not in roadmap["fields"][field]:
                problems.append(f"{item['key']}: unknown {field} {value}")
    return problems


def needs(item):
    """Keys of the items that must exist before this one can be created with its links."""
    return ([item["parent"]] if "parent" in item else []) + item.get("blocked_by", [])


def in_creation_order(items):
    """The items with parents and blockers first, otherwise in file order."""
    by_key = {item["key"]: item for item in items}
    ordered, visiting = {}, set()

    def visit(key):
        if key in ordered or key not in by_key:
            return
        if key in visiting:
            raise SyncError(f"the roadmap file has a circular dependency at {key}")
        visiting.add(key)
        for other in needs(by_key[key]):
            visit(other)
        ordered[key] = by_key[key]

    for item in items:
        visit(item["key"])
    return list(ordered.values())


def field_values(item):
    """Project field values that the roadmap states. An item with sub-issues has no size."""
    values = {"Status": item.get("status", "Backlog")}
    for field in ("Theme", "Risk", "Size"):
        if field.lower() in item:
            values[field] = item[field.lower()]
    return values


def work_order(roadmap):
    """The items that carry work (those with a size), release by release, blockers first."""
    items = {item["key"]: item for item in roadmap["items"]}
    parts = {}
    for item in roadmap["items"]:
        parts.setdefault(item.get("parent"), []).append(item["key"])
    order, visited = [], set()

    def blockers(item):
        inherited = blockers(items[item["parent"]]) if "parent" in item else []
        return inherited + item.get("blocked_by", [])

    def visit(key):
        if key in visited:
            return
        visited.add(key)
        for other in blockers(items[key]) + parts.get(key, []):
            visit(other)
        if key not in parts:
            order.append(items[key])

    for release in roadmap["releases"]:
        for item in roadmap["items"]:
            if item["release"] == release["version"] and item["key"] not in parts:
                visit(item["key"])
    return order


def forecast(roadmap):
    """Map each item key to its (start, target) dates. An item with sub-issues spans them."""
    schedule = roadmap["schedule"]
    day = datetime.date.fromisoformat(schedule["start"])
    dates = {}
    parents = {item["key"]: item.get("parent") for item in roadmap["items"]}
    for item in work_order(roadmap):
        end = day + datetime.timedelta(days=schedule["days"][item["size"]] - 1)
        key = item["key"]
        while key:
            start = dates[key][0] if key in dates else day
            dates[key] = (start, end)
            key = parents[key]
        day = end + datetime.timedelta(days=1)
    return {key: tuple(date.isoformat() for date in span) for key, span in dates.items()}


def wanted_values(item):
    """The field values and the dates of one item."""
    dates = {name: item[key] for name, key in zip(DATE_FIELDS, ("start", "target"), strict=True) if key in item}
    return dict(field_values(item), **dates)


def with_dates(text, dates):
    """The text of the items file with these dates in place of its own, its layout kept."""
    text = re.sub(r', "start": "[\d-]+", "target": "[\d-]+"', "", text)
    for item in json.loads(text)["items"]:
        if item["key"] in dates:
            title = f'"title": {json.dumps(item["title"], ensure_ascii=False)}'
            start, target = dates[item["key"]]
            text = text.replace(title, f'{title}, "start": "{start}", "target": "{target}"', 1)
    return text


def issue_body(item):
    parts = []
    if "today" in item:
        parts.append(f"**Today:** {item['today']}")
    if "change" in item:
        parts.append("**Change**\n\n" + "\n".join(f"- {line}" for line in item["change"]))
    if "decisions" in item:
        lines = "\n".join(f"- [ ] {line}" for line in item["decisions"])
        parts.append("**Decisions needed first**\n\n" + lines)
    if "note" in item:
        parts.append(item["note"])
    parts.append(f"<!-- roadmap-id: {item['key']} -->")
    return "\n\n".join(parts) + "\n"


def match_milestone(release, milestones):
    """The milestone whose title starts with the version, so a renamed one still matches."""
    pattern = re.compile(rf"v?{re.escape(release['version'])}(?![\d.]*\d)")
    return next((m for m in milestones if pattern.match(m["title"])), None)


def match_issues(items, issues):
    """Map each item key to its issue: by the marker first, then by the exact title."""
    by_marker, by_title = {}, {}
    for issue in sorted(issues, key=lambda issue: issue["number"]):
        marker = MARKER.search(issue["body"] or "")
        if marker:
            by_marker.setdefault(marker.group(1), issue)
        else:
            by_title.setdefault(issue["title"].strip().lower(), issue)
    found = {}
    for item in items:
        issue = by_marker.get(item["key"]) or by_title.get(item["title"].lower())
        if issue:
            found[item["key"]] = issue
    return found


def merged_options(name, wanted, existing):
    """Options for a single-select field, or None when none is missing.

    Existing options keep their id, so the values already set on items survive. GitHub's own
    three default statuses are renamed; any other existing option is kept as it is.
    """
    by_name = {option["name"].lower(): option for option in existing}
    untouched = [option["name"] for option in existing] == GITHUB_DEFAULT_STATUS
    if name == "Status" and untouched:
        by_name["backlog"] = by_name.pop("todo")
    if all(option.lower() in by_name for option in wanted) and not (name == "Status" and untouched):
        return None
    merged = []
    for index, option in enumerate(wanted):
        old = by_name.pop(option.lower(), None)
        color = OPTION_COLORS[index % len(OPTION_COLORS)]
        entry = {"name": option, "color": color, "description": ""}
        if old:
            entry.update(id=old["id"], description=old.get("description") or "")
            entry["color"] = old.get("color") or color
            if not untouched:
                entry["name"] = old["name"]
        merged.append(entry)
    for old in by_name.values():
        merged.append(
            {
                "id": old["id"],
                "name": old["name"],
                "color": old.get("color") or "GRAY",
                "description": old.get("description") or "",
            }
        )
    return merged


def open_blocking_issues(item, issues):
    """Numbers from the item's "blocked_by_issues" that are open issues on GitHub."""
    still_open = {issue["number"] for issue in issues if issue["state"] == "OPEN"}
    return [number for number in item.get("blocked_by_issues", []) if number in still_open]


def missing_links(item, issue, found, blocking_issues=()):
    """Milestone, parent and blockers in the roadmap that an existing issue does not have."""
    missing = {}
    if item["release"] and not issue["milestone"]:
        missing["milestone"] = item["release"]
    parent = found.get(item.get("parent"))
    if "parent" in item and not issue["parent"] and (parent is None or parent["state"] == "OPEN"):
        missing["parent"] = item["parent"]
    linked = set(issue["blocked_by"])
    blockers = [
        key
        for key in item.get("blocked_by", [])
        if key not in found or (found[key]["state"] == "OPEN" and found[key]["number"] not in linked)
    ]
    if blockers:
        missing["blocked_by"] = blockers
    numbers = [number for number in blocking_issues if number not in linked]
    if numbers:
        missing["blocked_by_issues"] = numbers
    return missing


def make_plan(roadmap, state, project_title, only_release=None, relink=False, reschedule=False):
    """Compare the roadmap with GitHub. Returns (actions, notes); an action is a dict."""
    actions, notes = [], []
    closed_releases = set()
    for release in roadmap["releases"]:
        existing = match_milestone(release, state["milestones"])
        if existing is None:
            actions.append({"do": "milestone", "release": release})
        else:
            if existing["title"] != milestone_title(release):
                notes.append(f'milestone "{existing["title"]}" is "{milestone_title(release)}" in the roadmap file')
            if existing["state"] == "closed":
                closed_releases.add(release["version"])

    project = state["project"]
    if project is None:
        actions.append({"do": "project", "title": project_title})
    fields = project["fields"] if project else {"Status": [{"id": "", "name": n} for n in GITHUB_DEFAULT_STATUS]}
    for name, wanted in roadmap["fields"].items():
        if name not in fields:
            actions.append({"do": "field", "name": name, "options": wanted})
        elif fields[name] is None:
            raise SyncError(f'the project has a field "{name}" that is not a single-select field')
        elif merged_options(name, wanted, fields[name]) is not None:
            actions.append({"do": "options", "name": name, "options": wanted})

    for name in DATE_FIELDS:
        if name not in fields:
            actions.append({"do": "date_field", "name": name})

    items = in_creation_order(roadmap["items"])
    if only_release:
        items = [item for item in items if item["release"] == only_release]
    found = match_issues(roadmap["items"], state["issues"])
    planned = set()
    for item in items:
        issue = found.get(item["key"])
        if issue is None:
            if item["release"] in closed_releases:
                notes.append(f'"{item["title"]}" is not created: milestone {item["release"]} is closed')
                continue
            available = {
                key for key in needs(item) if key in planned or (key in found and found[key]["state"] == "OPEN")
            }
            for key in needs(item):
                if key not in available and key not in found:
                    notes.append(f'"{item["title"]}" is created without its link to {key}, which does not exist yet')
            planned.add(item["key"])
            actions.append(
                {
                    "do": "issue",
                    "item": item,
                    "parent": item.get("parent") if item.get("parent") in available else None,
                    "blocked_by": [key for key in item.get("blocked_by", []) if key in available],
                    "blocked_by_issues": open_blocking_issues(item, state["issues"]),
                }
            )
            actions.append({"do": "values", "item": item, "values": wanted_values(item)})
            continue
        if issue["state"] != "OPEN":
            continue
        missing = missing_links(item, issue, found, open_blocking_issues(item, state["issues"]))
        if missing and relink:
            actions.append({"do": "relink", "item": item, "missing": missing})
        elif missing:
            notes.append(f'#{issue["number"]} "{issue["title"]}" has no {link_text(missing)} (--relink adds it)')
        current = (project or {"items": {}})["items"].get(issue["number"])
        values = {
            name: value
            for name, value in wanted_values(item).items()
            if name not in (current or {}) or (reschedule and name in DATE_FIELDS and current[name] != value)
        }
        if current is None or values:
            actions.append({"do": "values", "item": item, "values": values})
    return actions, notes


def issue_list(numbers):
    return ", ".join(f"#{number}" for number in numbers)


def link_text(missing):
    parts = []
    if "milestone" in missing:
        parts.append(f"milestone {missing['milestone']}")
    if "parent" in missing:
        parts.append(f"parent {missing['parent']}")
    if "blocked_by" in missing:
        parts.append('"blocked by" ' + ", ".join(missing["blocked_by"]))
    if "blocked_by_issues" in missing:
        parts.append('"blocked by" ' + issue_list(missing["blocked_by_issues"]))
    return "; ".join(parts)


def describe(action):
    """One line for the plan."""
    kind = action["do"]
    if kind == "milestone":
        gate = action["release"]["gate"] or "no gate in the roadmap yet"
        return f"create milestone  {milestone_title(action['release'])}  ({gate})"
    if kind == "project":
        return f"create project    {action['title']}  (private, linked to the repo)"
    if kind == "field":
        return f"create field      {action['name']}: {', '.join(action['options'])}"
    if kind == "date_field":
        return f"create date field {action['name']}"
    if kind == "options":
        return f"set options of    {action['name']}: {', '.join(action['options'])}"
    item = action["item"]
    if kind == "issue":
        links = [f"part of {action['parent']}"] if action["parent"] else []
        if action["blocked_by"]:
            links.append("blocked by " + ", ".join(action["blocked_by"]))
        if action["blocked_by_issues"]:
            links.append("blocked by " + issue_list(action["blocked_by_issues"]))
        if "type" in item:
            links.append(f"type {item['type']}")
        if item.get("labels"):
            links.append("labels " + ", ".join(item["labels"]))
        suffix = f"  [{'; '.join(links)}]" if links else ""
        return f"create issue      {item['release'] or 'later'}  {item['title']}{suffix}"
    if kind == "relink":
        return f"add links         {item['title']}: {link_text(action['missing'])}"
    values = ", ".join(f"{name}={value}" for name, value in action["values"].items())
    return f"project values    {item['title']}: {values or 'add to the project'}"


# --- GitHub access through gh ----------------------------------------------------------


def gh(*args, stdin=None):
    try:
        result = subprocess.run(["gh", *args], input=stdin, capture_output=True, encoding="utf-8")
    except FileNotFoundError:
        raise SyncError("gh is not installed or not on the path") from None
    if result.returncode != 0:
        raise SyncError(f"gh {' '.join(args[:3])} failed: {(result.stderr or result.stdout).strip()}")
    return result.stdout


def gh_write(*args, stdin=None):
    """Run one gh command that changes GitHub. Every write goes through here."""
    output = gh(*args, stdin=stdin)
    time.sleep(WRITE_PAUSE_SECONDS)
    return output


def graphql(query, run=gh, **variables):
    payload = json.dumps({"query": query, "variables": variables})
    return json.loads(run("api", "graphql", "--input", "-", stdin=payload))["data"]


def token_scopes():
    """Scopes of the gh token, or None when GitHub does not list them (fine-grained tokens)."""
    match = re.search(r"(?im)^x-oauth-scopes:(.*)$", gh("api", "-i", "user"))
    return {scope.strip() for scope in match.group(1).split(",")} if match else None


def read_milestones(repo):
    pages = json.loads(gh("api", "--paginate", "--slurp", f"repos/{repo}/milestones?state=all&per_page=100"))
    return [milestone for page in pages for milestone in page]


def read_issues(repo):
    names = "number,title,state,body,milestone,parent,blockedBy,url"
    issues = json.loads(gh("issue", "list", "-R", repo, "--state", "all", "--limit", str(ISSUE_LIMIT), "--json", names))
    for issue in issues:
        blocked_by = issue["blockedBy"] or []
        if isinstance(blocked_by, dict):
            blocked_by = blocked_by["nodes"]
        issue["blocked_by"] = [blocker["number"] for blocker in blocked_by]
    return issues


PROJECTS_QUERY = """
query($owner: String!, $name: String!) {
  repository(owner: $owner, name: $name) {
    projectsV2(first: 50) { nodes { id number title closed url } }
    owner { ... on ProjectV2Owner { projectsV2(first: 100) { nodes { id number title closed url } } } }
  }
}"""

PROJECT_QUERY = """
query($id: ID!, $after: String) {
  node(id: $id) { ... on ProjectV2 {
    fields(first: 50) { nodes {
      ... on ProjectV2FieldCommon { id name }
      ... on ProjectV2SingleSelectField { options { id name color description } }
    } }
    items(first: 100, after: $after) {
      pageInfo { hasNextPage endCursor }
      nodes {
        id
        content { ... on Issue { number repository { nameWithOwner } } }
        fieldValues(first: 30) { nodes {
          ... on ProjectV2ItemFieldSingleSelectValue { name field { ... on ProjectV2FieldCommon { name } } }
          ... on ProjectV2ItemFieldDateValue { date field { ... on ProjectV2FieldCommon { name } } }
        } }
      }
    }
  } }
}"""


def find_project(repo, title, number):
    """The project to use, or None when the script has to create it."""
    owner, name = repo.split("/")
    data = graphql(PROJECTS_QUERY, owner=owner, name=name)["repository"]
    linked = [p for p in data["projectsV2"]["nodes"] if not p["closed"]]
    owned = [p for p in data["owner"]["projectsV2"]["nodes"] if not p["closed"]]
    if number is not None:
        match = next((p for p in owned if p["number"] == number), None)
        if match is None:
            raise SyncError(f"{owner} has no open project number {number}")
        return match
    matches = [p for p in owned if p["title"].strip().lower() == title.lower()]
    if len(matches) > 1:
        raise SyncError(f'several projects are named "{title}". Choose one with --project NUMBER')
    if not matches and linked:
        names = ", ".join(f'{p["number"]} "{p["title"]}"' for p in linked)
        raise SyncError(f"the repo is already linked to: {names}. Choose one with --project NUMBER")
    return matches[0] if matches else None


def read_project(project, repo):
    """The project with its single-select fields (None for other kinds) and its items' values."""
    fields, field_ids, items, item_ids, after = {}, {}, {}, {}, None
    while True:
        node = graphql(PROJECT_QUERY, id=project["id"], after=after)["node"]
        for field in node["fields"]["nodes"]:
            fields[field["name"]] = field.get("options")
            field_ids[field["name"]] = field["id"]
        for item in node["items"]["nodes"]:
            content = item["content"] or {}
            if content.get("repository", {}).get("nameWithOwner", "").lower() != repo.lower():
                continue
            values = [value for value in item["fieldValues"]["nodes"] if value]
            items[content["number"]] = {value["field"]["name"]: value.get("name") or value["date"] for value in values}
            item_ids[content["number"]] = item["id"]
        if not node["items"]["pageInfo"]["hasNextPage"]:
            return dict(project, fields=fields, field_ids=field_ids, items=items, item_ids=item_ids)
        after = node["items"]["pageInfo"]["endCursor"]


# --- Carrying out the plan -------------------------------------------------------------


class Applier:
    """Carries out the actions in order and remembers the numbers that GitHub gives."""

    def __init__(self, roadmap, state, repo):
        self.repo, self.owner = repo, repo.split("/")[0]
        self.releases = {release["version"]: release for release in roadmap["releases"]}
        self.milestones = list(state["milestones"])
        self.project = state["project"]
        found = match_issues(roadmap["items"], state["issues"])
        self.issues = {key: {"number": issue["number"], "url": issue["url"]} for key, issue in found.items()}

    def run(self, action):
        getattr(self, "do_" + action["do"])(action)

    def milestone_name(self, version):
        return match_milestone(self.releases[version], self.milestones)["title"]

    def do_milestone(self, action):
        release = action["release"]
        body = json.dumps({"title": milestone_title(release), "description": milestone_description(release)})
        created = gh_write("api", "--method", "POST", f"repos/{self.repo}/milestones", "--input", "-", stdin=body)
        self.milestones.append(json.loads(created))

    def do_project(self, action):
        created = json.loads(
            gh_write("project", "create", "--owner", self.owner, "--title", action["title"], "--format", "json")
        )
        gh_write("project", "link", str(created["number"]), "--owner", self.owner, "--repo", self.repo)
        self.project = read_project(created, self.repo)

    def do_field(self, action):
        gh_write(
            "project",
            "field-create",
            str(self.project["number"]),
            "--owner",
            self.owner,
            "--name",
            action["name"],
            "--data-type",
            "SINGLE_SELECT",
            "--single-select-options",
            ",".join(action["options"]),
        )
        self.project = read_project(self.project, self.repo)

    def do_date_field(self, action):
        gh_write(
            "project",
            "field-create",
            str(self.project["number"]),
            "--owner",
            self.owner,
            "--name",
            action["name"],
            "--data-type",
            "DATE",
        )
        self.project = read_project(self.project, self.repo)

    def do_options(self, action):
        options = merged_options(action["name"], action["options"], self.project["fields"][action["name"]])
        if options is None:
            return
        query = """mutation($field: ID!, $options: [ProjectV2SingleSelectFieldOptionInput!]) {
          updateProjectV2Field(input: {fieldId: $field, singleSelectOptions: $options}) { clientMutationId } }"""
        graphql(query, run=gh_write, field=self.project["field_ids"][action["name"]], options=options)
        self.project = read_project(self.project, self.repo)

    def do_issue(self, action):
        item = action["item"]
        args = ["issue", "create", "-R", self.repo, "--title", item["title"], "--body-file", "-"]
        if item["release"]:
            args += ["--milestone", self.milestone_name(item["release"])]
        if action["parent"]:
            args += ["--parent", str(self.issues[action["parent"]]["number"])]
        if action["blocked_by"] or action["blocked_by_issues"]:
            args += ["--blocked-by", self.numbers(action["blocked_by"], action["blocked_by_issues"])]
        for label in item.get("labels", []):
            args += ["--label", label]
        if "type" in item:
            args += ["--type", item["type"]]
        url = gh_write(*args, stdin=issue_body(item)).strip().splitlines()[-1]
        self.issues[item["key"]] = {"number": int(url.rsplit("/", 1)[1]), "url": url}

    def do_relink(self, action):
        missing = action["missing"]
        args = ["issue", "edit", str(self.issues[action["item"]["key"]]["number"]), "-R", self.repo]
        if "milestone" in missing:
            args += ["--milestone", self.milestone_name(missing["milestone"])]
        if missing.get("parent") in self.issues:
            args += ["--parent", str(self.issues[missing["parent"]]["number"])]
        blockers = [key for key in missing.get("blocked_by", []) if key in self.issues]
        issues = missing.get("blocked_by_issues", [])
        if blockers or issues:
            args += ["--add-blocked-by", self.numbers(blockers, issues)]
        if len(args) > 5:
            gh_write(*args)

    def do_values(self, action):
        issue = self.issues[action["item"]["key"]]
        item_id = self.project["item_ids"].get(issue["number"])
        if item_id is None:
            item_id = self.add_to_project(issue)
        parts, types, variables = [], [], {"project": self.project["id"], "item": item_id}
        for index, (name, value) in enumerate(action["values"].items()):
            kind, field_value = "date", value
            if name not in DATE_FIELDS:
                options = {option["name"].lower(): option["id"] for option in self.project["fields"][name]}
                kind, field_value = "singleSelectOptionId", options[value.lower()]
            types.append("Date" if kind == "date" else "String")
            variables[f"f{index}"] = self.project["field_ids"][name]
            variables[f"o{index}"] = field_value
            parts.append(
                f"v{index}: updateProjectV2ItemFieldValue(input: {{projectId: $project, itemId: $item, "
                f"fieldId: $f{index}, value: {{{kind}: $o{index}}}}}) {{ clientMutationId }}"
            )
        if parts:
            extra = "".join(f", $f{i}: ID!, $o{i}: {kind}!" for i, kind in enumerate(types))
            graphql(f"mutation($project: ID!, $item: ID!{extra}) {{ {' '.join(parts)} }}", run=gh_write, **variables)

    def add_to_project(self, issue):
        """The project item of an issue. GitHub may have added the issue already, for example through
        a project workflow, so an "already exists" answer is looked up in the project instead."""
        try:
            added = gh_write(
                "project",
                "item-add",
                str(self.project["number"]),
                "--owner",
                self.owner,
                "--url",
                issue["url"],
                "--format",
                "json",
            )
            return json.loads(added)["id"]
        except SyncError as error:
            if "already exists" not in str(error):
                raise
        self.project = read_project(self.project, self.repo)
        item_id = self.project["item_ids"].get(issue["number"])
        if item_id is None:
            raise SyncError(
                f"#{issue['number']} is already in the project but could not be read there. "
                "Run the apply again in a moment."
            )
        return item_id

    def numbers(self, keys, issue_numbers=()):
        """Issue numbers for gh: those of the item keys, then the given ones, each once."""
        numbers = [self.issues[key]["number"] for key in keys] + list(issue_numbers)
        return ",".join(str(number) for number in dict.fromkeys(numbers))


# --- Command line ----------------------------------------------------------------------


def parse_args(argv):
    parser = argparse.ArgumentParser(
        description="Create the roadmap on GitHub. Prints the plan only, unless --apply is given."
    )
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dry-run", action="store_true", help="print the plan and write nothing (the default)")
    mode.add_argument("--apply", action="store_true", help="carry out the plan on GitHub")
    parser.add_argument("--release", metavar="VERSION", help="limit the issues to one release, for example 0.3")
    parser.add_argument(
        "--relink", action="store_true", help="add missing milestones and links to existing open issues"
    )
    parser.add_argument(
        "--reschedule", action="store_true", help="work the dates out again, for the items file and open issues"
    )
    parser.add_argument("--project", type=int, metavar="NUMBER", help="use this existing project")
    parser.add_argument("--project-title", default=PROJECT_TITLE, help="title of the project (default: %(default)s)")
    parser.add_argument("--repo", default=REPO, help="repository (default: %(default)s)")
    return parser.parse_args(argv)


def read_state(args):
    """What GitHub holds now, and whether the project part could be read."""
    scopes = token_scopes()
    can_write = scopes is None or "project" in scopes
    can_read = can_write or "read:project" in scopes
    if args.apply and not can_write:
        raise SyncError("the gh login cannot edit projects. Run: gh auth refresh -s project\nNothing was changed.")
    state = {"milestones": read_milestones(args.repo), "issues": read_issues(args.repo), "project": None}
    if can_read:
        project = find_project(args.repo, args.project_title, args.project)
        state["project"] = read_project(project, args.repo) if project else None
    return state, can_read


def print_plan(actions, notes, state, project_read):
    print(
        f"On GitHub now: {len(state['milestones'])} milestones, {len(state['issues'])} issues, "
        + (
            f'project "{state["project"]["title"]}"'
            if state["project"]
            else "no matching project"
            if project_read
            else "projects NOT READ"
        )
    )
    if not project_read:
        print(
            "The gh login cannot read projects, so the project lines below assume that none exists.\n"
            "To check for real: gh auth refresh -s project"
        )
    print()
    for action in actions:
        print("  " + describe(action))
    if notes:
        print("\nNotes (nothing is changed for these):")
        for note in notes:
            print("  " + note)
    counts = {}
    for action in actions:
        counts[action["do"]] = counts.get(action["do"], 0) + 1
    names = {
        "milestone": "milestones",
        "project": "project",
        "field": "fields",
        "date_field": "date fields",
        "options": "option lists",
        "issue": "issues",
        "relink": "issues to link",
        "values": "issues with project values",
    }
    total = ", ".join(f"{count} {names[kind]}" for kind, count in counts.items())
    print(f"\nPlan: {total or 'nothing to do'}.")


def main(argv=None):
    for stream in (sys.stdout, sys.stderr):
        stream.reconfigure(encoding="utf-8")
    args = parse_args(argv)
    try:
        text = ITEMS_FILE.read_text(encoding="utf-8")
        roadmap = json.loads(text)
        if args.reschedule:
            text = with_dates(text, forecast(roadmap))
            roadmap = json.loads(text)
        problems = roadmap_problems(roadmap)
        if args.release and args.release not in {release["version"] for release in roadmap["releases"]}:
            problems.append(f"unknown release {args.release}")
        if problems:
            raise SyncError("; ".join(problems))
        state, project_read = read_state(args)
        actions, notes = make_plan(roadmap, state, args.project_title, args.release, args.relink, args.reschedule)
        print_plan(actions, notes, state, project_read)
        if not args.apply:
            print("Dry run: nothing was changed. Add --apply to carry it out.")
            return 0
        if args.reschedule:
            ITEMS_FILE.write_text(text, encoding="utf-8")
        applier = Applier(roadmap, state, args.repo)
        for number, action in enumerate(actions, start=1):
            print(f"[{number}/{len(actions)}] {describe(action)}", flush=True)
            applier.run(action)
    except SyncError as error:
        print(f"roadmap_sync: {error}", file=sys.stderr)
        if args.apply:
            print("Run the dry run again to see what is left. A new run carries on from there.", file=sys.stderr)
        return 1
    print("Done.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
