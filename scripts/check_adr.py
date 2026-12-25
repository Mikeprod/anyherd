"""Check the decision records (docs/adr) and the roadmap (docs/ROADMAP.md).

ADR checks:

1. File names are NNNN-slug.md with a unique number.
2. The first line is "# ADR-NNNN: <title>" with the same number as the file name.
3. The record has a "- Status:" line with an allowed value, a "- Date:" line, and the
   sections Context, Decision and Consequences.
4. docs/adr/README.md lists every record once, and every link in its index resolves.
5. Every link from docs/DESIGN.md to a record in docs/adr resolves, and every ADR number it
   names exists. It names every record that is not superseded.
5a. The "- Design sections:" line of a record names sections that exist in docs/DESIGN.md, and
   the index in docs/adr/README.md gives the same sections.
5b. The "- Open questions:" line of a record names the same questions as docs/OPEN-QUESTIONS.md
   gives for that record.
5c. The "- Milestones:" line of a record names the same items as the milestone table in
   docs/ROADMAP.md gives for that record.

Roadmap checks (docs/ROADMAP.md):

6. The milestone table under "## Milestones" has a Status column with an allowed value.
7. Each entry in docs/STATUS-LOG.md is headed "### Status check YYYY-MM-DD", and the dates
   never go backwards (the log is appended, not rewritten).

Open question checks (docs/OPEN-QUESTIONS.md):

8. The table has four cells per row (number, question, status, record). The numbers run
   1 to N in order, with no gaps and no repeats.
9. A status starts with Answered, Decided or Open. Every row that is not Open names at least
   one record, and every ADR number it names exists.

Reference checks:

10. No file names the old location, "DESIGN section 12" or "DESIGN.md section 12". The open
    questions live in docs/OPEN-QUESTIONS.md.

Usage (from the repo root): python -I scripts/check_adr.py
Exit status 0 when every check holds, 1 otherwise.
"""

import os
import re
import sys

ADR_DIR = os.path.join("docs", "adr")
DESIGN = os.path.join("docs", "DESIGN.md")
ROADMAP = os.path.join("docs", "ROADMAP.md")
STATUS_LOG = os.path.join("docs", "STATUS-LOG.md")
OPEN_QUESTIONS = os.path.join("docs", "OPEN-QUESTIONS.md")

ADR_FILE = re.compile(r"^(\d{4})-[a-z0-9]+(-[a-z0-9]+)*\.md$")
STATUS_VALUES = {"Proposed", "Accepted", "Deprecated"}
SUPERSEDED = re.compile(r"^Superseded by ADR-\d{4}$")
REQUIRED_SECTIONS = ["## Context", "## Decision", "## Consequences"]
MILESTONE_STATUS = {"Done", "In progress", "Not started", "Blocked", "Closed"}
LOG_HEADING = re.compile(r"^### Status check (\d{4}-\d{2}-\d{2})$")
QUESTION_STATUS = re.compile(r"^(Answered|Decided|Open)\b")
OLD_LOCATION = re.compile(r"DESIGN(\.md)?[`\s]+section 12", re.IGNORECASE)
# Files that may name the old location: this script, which names it to detect it.
OLD_LOCATION_SKIP = {os.path.join("scripts", "check_adr.py")}
REFERENCE_DIRS = [
    ("docs", (".md",)),
    (".claude", (".md",)),
    ("crates", (".rs",)),
    ("bin", (".rs",)),
    ("scripts", (".py", ".ps1", ".sh")),
]
REFERENCE_FILES = ["CLAUDE.md", "README.md"]


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read().replace("\r\n", "\n")


def record_files():
    names = sorted(
        name
        for name in os.listdir(ADR_DIR)
        if name not in ("README.md", "TEMPLATE.md") and name.endswith(".md")
    )
    return names


def check_records(problems):
    numbers = {}
    for name in record_files():
        match = ADR_FILE.match(name)
        if not match:
            problems.append(f"{name}: file name must be NNNN-slug.md")
            continue
        number = match.group(1)
        if number in numbers:
            problems.append(f"{name}: number {number} is already used by {numbers[number]}")
        numbers[number] = name
        check_record(name, number, problems)
    return numbers


def check_record(name, number, problems):
    path = os.path.join(ADR_DIR, name)
    text = read(path)
    lines = text.split("\n")
    title = re.match(r"^# ADR-(\d{4}): \S", lines[0]) if lines else None
    if not title or title.group(1) != number:
        problems.append(f"{name}: first line must be '# ADR-{number}: <title>'")
    status = re.search(r"^- Status: (.+)$", text, re.M)
    if not status:
        problems.append(f"{name}: missing '- Status:' line")
    else:
        value = status.group(1).strip()
        if value not in STATUS_VALUES and not SUPERSEDED.match(value):
            problems.append(f"{name}: status '{value}' is not one of {sorted(STATUS_VALUES)} or 'Superseded by ADR-NNNN'")
    if not re.search(r"^- Date: \S", text, re.M):
        problems.append(f"{name}: missing '- Date:' line")
    for section in REQUIRED_SECTIONS:
        if not re.search(rf"^{re.escape(section)}$", text, re.M):
            problems.append(f"{name}: missing section '{section}'")


def linked_records(text):
    return set(re.findall(r"adr/(\d{4}-[a-z0-9-]+\.md)", text))


def check_index(numbers, problems):
    index_path = os.path.join(ADR_DIR, "README.md")
    index = read(index_path)
    listed = re.findall(r"\]\((\d{4}-[a-z0-9-]+\.md)\)", index)
    for name in set(listed):
        if not os.path.exists(os.path.join(ADR_DIR, name)):
            problems.append(f"adr/README.md links to {name}, which does not exist")
    for name in record_files():
        if ADR_FILE.match(name) and listed.count(name) != 1:
            problems.append(f"adr/README.md must list {name} exactly once")


def check_design_links(problems):
    for name in linked_records(read(DESIGN)):
        if not os.path.exists(os.path.join(ADR_DIR, name)):
            problems.append(f"docs/DESIGN.md links to {name}, which does not exist")


def section_numbers(value):
    """The numbers in a list such as "5, 7 (steps 2 and 3)", without the notes in brackets."""
    return re.findall(r"\d+", re.sub(r"\([^)]*\)", "", value))


def design_sections(text):
    match = re.search(r"^- Design sections: (.+)$", text, re.M)
    return section_numbers(match.group(1)) if match else []


def check_design_sections(numbers, problems):
    design = read(DESIGN)
    existing = set(re.findall(r"^## (\d+)\. ", design, re.M))
    for number in sorted(set(re.findall(r"ADR-(\d{4})", design)) - set(numbers)):
        problems.append(f"docs/DESIGN.md names ADR-{number}, which does not exist")
    for number, name in numbers.items():
        superseded = re.search(r"^- Status: Superseded", read(os.path.join(ADR_DIR, name)), re.M)
        if f"ADR-{number}" not in design and not superseded:
            problems.append(f"docs/DESIGN.md does not name ADR-{number}")
    index = read(os.path.join(ADR_DIR, "README.md"))
    listed = dict(re.findall(r"^\| \[(\d{4})\].*\|([^|]*)\|$", index, re.M))
    for number, name in numbers.items():
        sections = design_sections(read(os.path.join(ADR_DIR, name)))
        if not sections:
            problems.append(f"{name}: '- Design sections:' names no section")
        for section in sections:
            if section not in existing:
                problems.append(f"{name}: docs/DESIGN.md has no section {section}")
        if section_numbers(listed.get(number, "")) != sections:
            problems.append(f"adr/README.md: the sections of ADR-{number} differ from the record's ({', '.join(sections)})")


def check_answered_questions(numbers, rows, problems):
    for number, name in numbers.items():
        match = re.search(r"^- Open questions: (.+)$", read(os.path.join(ADR_DIR, name)), re.M)
        named = section_numbers(match.group(1)) if match else []
        expected = [cells[0] for cells in rows if number in record_numbers(cells[-1])]
        if named != expected:
            problems.append(f"{name}: '- Open questions:' should name {', '.join(expected) or 'none (leave the line out)'}")


def check_record_milestones(numbers, problems):
    if not os.path.exists(ROADMAP):
        return
    rows = milestone_rows(read(ROADMAP)) or []
    for number, name in numbers.items():
        match = re.search(r"^- Milestones: (.+)$", read(os.path.join(ADR_DIR, name)), re.M)
        named = re.findall(r"\[(\w+)\]\(\.\./ROADMAP\.md#milestones\)", match.group(1)) if match else []
        expected = [cells[0] for cells in rows if number in record_numbers(cells[-1])]
        if named != expected:
            problems.append(f"{name}: '- Milestones:' should link {', '.join(expected) or 'none (leave the line out)'}")


def record_numbers(cell):
    return re.findall(r"\d{4}", cell)


def milestone_rows(text):
    section = re.search(r"^## Milestones\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not section:
        return None
    rows = []
    for line in section.group(1).split("\n"):
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        rows.append(cells)
    return rows


def check_roadmap(problems):
    if not os.path.exists(ROADMAP):
        problems.append("docs/ROADMAP.md is missing")
        return
    text = read(ROADMAP)
    rows = milestone_rows(text)
    if rows is None:
        problems.append("docs/ROADMAP.md has no '## Milestones' section")
    else:
        header = rows[0] if rows else []
        if "Status" not in header:
            problems.append("docs/ROADMAP.md milestone table needs a 'Status' column")
        else:
            column = header.index("Status")
            for cells in rows[2:]:
                if column >= len(cells):
                    problems.append(f"docs/ROADMAP.md milestone row has no status: {cells[0]}")
                    continue
                if cells[column] not in MILESTONE_STATUS:
                    problems.append(
                        f"docs/ROADMAP.md milestone '{cells[0]}' has status '{cells[column]}'; "
                        f"allowed: {sorted(MILESTONE_STATUS)}"
                    )
    check_log(problems)


def check_log(problems):
    if not os.path.exists(STATUS_LOG):
        problems.append("docs/STATUS-LOG.md is missing")
        return
    previous = None
    for line in read(STATUS_LOG).split("\n"):
        if not line.startswith("### "):
            continue
        match = LOG_HEADING.match(line)
        if not match:
            problems.append(f"docs/STATUS-LOG.md log heading must be '### Status check YYYY-MM-DD': {line}")
            continue
        date = match.group(1)
        if previous and date < previous:
            problems.append(f"docs/STATUS-LOG.md status log goes backwards at {date} (after {previous})")
        previous = date


def question_rows(text):
    rows = []
    for line in text.split("\n"):
        if not line.startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if cells and cells[0].isdigit():
            rows.append(cells)
    return rows


def check_question_numbers(rows, problems):
    numbers = [int(cells[0]) for cells in rows]
    if numbers != list(range(1, len(rows) + 1)):
        problems.append("docs/OPEN-QUESTIONS.md: question numbers must run 1 to N in order, with no gaps or repeats")


def check_question(cells, numbers, problems):
    number, _question, status, record = cells
    if len(cells) != 4:
        problems.append(f"docs/OPEN-QUESTIONS.md: question {number} must have four cells")
        return
    if not QUESTION_STATUS.match(status):
        problems.append(f"docs/OPEN-QUESTIONS.md: question {number} status must start with Answered, Decided or Open")
    refs = record_numbers(record)
    if not status.startswith("Open") and not refs:
        problems.append(f"docs/OPEN-QUESTIONS.md: question {number} names no record")
    for ref in refs:
        if ref not in numbers:
            problems.append(f"docs/OPEN-QUESTIONS.md: question {number} names ADR-{ref}, which does not exist")


def check_open_questions(numbers, problems):
    if not os.path.exists(OPEN_QUESTIONS):
        problems.append("docs/OPEN-QUESTIONS.md is missing")
        return
    rows = question_rows(read(OPEN_QUESTIONS))
    if not rows:
        problems.append("docs/OPEN-QUESTIONS.md has no question rows")
        return
    check_question_numbers(rows, problems)
    for cells in rows:
        check_question(cells, numbers, problems)
    check_answered_questions(numbers, rows, problems)


def reference_files():
    for name in REFERENCE_FILES:
        if os.path.exists(name):
            yield name
    for folder, suffixes in REFERENCE_DIRS:
        for root, _dirs, files in os.walk(folder):
            for name in files:
                if name.endswith(suffixes):
                    yield os.path.join(root, name)


def check_old_location(problems):
    for path in reference_files():
        if os.path.normpath(path) in OLD_LOCATION_SKIP:
            continue
        for number, line in enumerate(read(path).split("\n"), start=1):
            if OLD_LOCATION.search(line):
                problems.append(f"{path}:{number} names the old open-question location (DESIGN section 12)")


def main():
    problems = []
    numbers = check_records(problems)
    check_index(numbers, problems)
    check_design_links(problems)
    check_design_sections(numbers, problems)
    check_record_milestones(numbers, problems)
    check_roadmap(problems)
    check_open_questions(numbers, problems)
    check_old_location(problems)
    if problems:
        print(f"check_adr: {len(problems)} problem(s):")
        for problem in problems:
            print(f"  {problem}")
        return 1
    print(f"check_adr: {len(numbers)} decision records and the roadmap are consistent.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
