"""Check that the agent prompts and the hard rules in CLAUDE.md stay in step.

Three things are checked:

1. Citations. An agent prompt cites a root hard rule as: rule N "title". The title must
   be a phrase from that rule's text, ignoring case, bold and backticks. The safety
   reviewer must cite each of the seven safety rules (1 to 7).
2. Mentions. A prompt that says "hard rule N" or "hard rules N to M" must name rules that
   exist in CLAUDE.md. Only the number is checked, not the wording.
3. The lock. docs/hard-rules.lock.json holds, for each hard rule, its title and a SHA-256 of
   its exact wording. A rule whose wording differs from the lock fails the check and names
   the agents that cite it. A deliberate change is accepted by running this script with
   --update, which rewrites the lock; the lock diff then shows in review.

Exit status is 0 when all hold, 1 otherwise. Reads everything; writes the lock only with
--update. Standard library only.

Run from anywhere:  python -I scripts/checks/check_agent_rules.py [--update]
"""

import glob
import hashlib
import json
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
CLAUDE = os.path.join(ROOT, "CLAUDE.md")
LOCK = os.path.join(ROOT, "docs", "hard-rules.lock.json")
REQUIRED = {"agents/safety-rules-reviewer/agent.md": range(1, 8)}
UPDATE_COMMAND = "python -I scripts/checks/check_agent_rules.py --update"

RULE = re.compile(r"^(\d+)\.\s+(.*)$")
CITE = re.compile(r'rule (\d+) "([^"]+)"')
MENTION = re.compile(r"hard rules? (\d+)(?: to (\d+))?", re.IGNORECASE)
TITLE = re.compile(r"\*\*(.+?)\*\*")


def normalise(text):
    """Lower case, without bold and backticks, with single spaces."""
    text = text.replace("**", "").replace("`", "").lower()
    return " ".join(text.split())


def raw_rules(text):
    """Return {number: rule text as written} from the Hard rules section of CLAUDE.md."""
    match = re.search(r"^## Hard rules\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not match:
        return {}
    rules = {}
    for line in match.group(1).splitlines():
        found = RULE.match(line.strip())
        if found:
            rules[int(found.group(1))] = " ".join(found.group(2).split())
    return rules


def hard_rules(text):
    """Return {number: normalised rule text}, for matching citations."""
    return {number: normalise(raw) for number, raw in raw_rules(text).items()}


def digest(raw):
    """SHA-256 of the exact wording, with whitespace runs collapsed."""
    return hashlib.sha256(" ".join(raw.split()).encode("utf-8")).hexdigest()


def title_of(raw):
    match = TITLE.search(raw)
    return match.group(1) if match else ""


def lock_for(raw_by_number):
    """The lock content for the given rules: {"1": {"title": ..., "sha256": ...}, ...}."""
    return {
        str(number): {"title": title_of(raw), "sha256": digest(raw)}
        for number, raw in sorted(raw_by_number.items())
    }


def write_lock(raw_by_number, path=LOCK):
    with open(path, "w", encoding="utf-8", newline="\n") as handle:
        json.dump(lock_for(raw_by_number), handle, indent=2, ensure_ascii=False)
        handle.write("\n")


def read_lock(path=LOCK):
    """The lock content, or None when the file does not exist."""
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def citations(text):
    """Return [(number, title)] for every rule citation in an agent prompt."""
    return [(int(number), title) for number, title in CITE.findall(text)]


def mentioned_numbers(text):
    """Return the rule numbers named as "hard rule N" or "hard rules N to M"."""
    numbers = set()
    for match in MENTION.finditer(text):
        first = int(match.group(1))
        last = int(match.group(2)) if match.group(2) else first
        numbers.update(range(first, last + 1))
    return numbers


def cited_by(number, prompts):
    """The agent prompts that cite or mention a rule, sorted."""
    return sorted(
        path
        for path, text in prompts.items()
        if any(n == number for n, _ in citations(text)) or number in mentioned_numbers(text)
    )


def citation_problems(rules, prompts):
    found = []
    for path, text in sorted(prompts.items()):
        for number, title in citations(text):
            if number not in rules:
                found.append(f"{path}: cites rule {number}, which is not a hard rule in CLAUDE.md")
            elif normalise(title) not in rules[number]:
                found.append(f"{path}: rule {number} \"{title}\" is not in that rule's text")
    for path, numbers in REQUIRED.items():
        cited = {number for number, _ in citations(prompts.get(path, ""))}
        for number in numbers:
            if number not in cited:
                found.append(f"{path}: does not cite hard rule {number}")
    return found


def mention_problems(rules, prompts):
    found = []
    for path, text in sorted(prompts.items()):
        for number in sorted(mentioned_numbers(text) - set(rules)):
            found.append(f"{path}: mentions hard rule {number}, which is not in CLAUDE.md")
    return found


def lock_problems(raw_by_number, lock, prompts):
    if lock is None:
        return [f"docs/hard-rules.lock.json is missing. Create it with: {UPDATE_COMMAND}"]
    found = []
    for number, raw in sorted(raw_by_number.items()):
        entry = lock.get(str(number))
        if entry is None:
            found.append(f"hard rule {number} is not in docs/hard-rules.lock.json. Run: {UPDATE_COMMAND}")
        elif entry["sha256"] != digest(raw):
            citing = ", ".join(cited_by(number, prompts)) or "no agent prompt"
            found.append(
                f"hard rule {number} changed since docs/hard-rules.lock.json was written. "
                f"Cited by: {citing}. Check those prompts, then run: {UPDATE_COMMAND}"
            )
    for key in sorted(lock, key=int):
        if int(key) not in raw_by_number:
            found.append(f"docs/hard-rules.lock.json lists hard rule {key}, which CLAUDE.md no longer has")
    return found


def problems(raw_by_number, prompts, lock):
    rules = {number: normalise(raw) for number, raw in raw_by_number.items()}
    return (
        citation_problems(rules, prompts)
        + mention_problems(rules, prompts)
        + lock_problems(raw_by_number, lock, prompts)
    )


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def load_prompts():
    prompts = {}
    for path in glob.glob(os.path.join(ROOT, "agents", "*", "agent.md")):
        rel = os.path.relpath(path, ROOT).replace(os.sep, "/")
        prompts[rel] = read(path)
    return prompts


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    raw_by_number = raw_rules(read(CLAUDE))
    if "--update" in argv:
        write_lock(raw_by_number)
        print(f"check_agent_rules: wrote docs/hard-rules.lock.json for {len(raw_by_number)} rules.")
    prompts = load_prompts()
    found = problems(raw_by_number, prompts, read_lock())
    if found:
        print(f"check_agent_rules: {len(found)} problem(s):")
        for problem in found:
            print(f"  {problem}")
        return 1
    print(f"check_agent_rules: {len(prompts)} agent prompts and {len(raw_by_number)} hard rules agree.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
