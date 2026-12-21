//! The dry run as text, and the structures it is built from.

/// One object the move would copy, and why it is in the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveLine {
    pub id: String,
    pub name: String,
    pub type_key: String,
    pub reason: String,
}

/// A selected or linked object the move holds out, because its type cannot be
/// created in the target. The TUI copy holds the same objects out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldLine {
    pub id: String,
    pub name: String,
    pub type_key: String,
    pub reason: String,
}

/// A moved object that would duplicate objects already in the target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateLine {
    pub name: String,
    pub type_key: String,
    pub existing: usize,
}

/// A moved file the target already holds with the same contents. It is not uploaded:
/// the copy points at the target's file (ADR-0037).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReusedLine {
    pub id: String,
    pub name: String,
}

/// Everything the dry run prints.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    pub source: String,
    pub target: String,
    pub moves: Vec<MoveLine>,
    pub already_in_target: Vec<String>,
    pub in_bin: Vec<String>,
    /// Links the copy keeps as plain text: a mention or body link the plan drops.
    pub dropped: Vec<String>,
    pub held: Vec<HeldLine>,
    pub duplicates: Vec<DuplicateLine>,
    /// Moved files held since the target already has them, not uploaded.
    pub reused: Vec<ReusedLine>,
    pub schema: Vec<String>,
    /// Rows of the ids file that name another space. They are not moved.
    pub skipped_other_space: usize,
}

/// The dry run as the text the command prints. The verdict comes first: the move
/// is ready, blocked, or has nothing to move. Then what blocks it, what it would
/// move, what is held out, and the notes. Ids appear only with `show_ids`.
/// Sections with nothing to report are left out; the verdict covers the rest.
pub fn format(report: &Report, show_ids: bool) -> String {
    let mut out = vec![
        format!(
            "Dry run from \"{}\" to \"{}\". Nothing is written.",
            report.source, report.target
        ),
        String::new(),
        verdict(report),
    ];
    if has_blockers(report) {
        out.push(String::new());
        out.extend(blockers_text(report));
    }
    if !report.moves.is_empty() {
        out.push(String::new());
        out.push(format!("Will move ({}):", report.moves.len()));
        out.extend(moves_table(&report.moves, show_ids));
    }
    if !report.reused.is_empty() {
        out.push(String::new());
        out.push(format!(
            "Held since it already exists, not uploaded ({}):",
            report.reused.len()
        ));
        out.extend(reused_table(&report.reused, show_ids));
    }
    if !report.held.is_empty() {
        out.push(String::new());
        out.push(format!(
            "Held out, the target cannot create their type ({}):",
            report.held.len()
        ));
        out.extend(held_table(&report.held, show_ids));
    }
    let notes = notes_text(report, show_ids);
    if !notes.is_empty() {
        out.push(String::new());
        out.push("Notes:".to_owned());
        out.extend(notes.into_iter().map(|line| format!("  {line}")));
    }
    out.join("\n")
}

/// Whether the command line refuses the run: duplicates or schema steps.
pub(super) fn has_blockers(report: &Report) -> bool {
    !report.duplicates.is_empty() || !report.schema.is_empty()
}

pub(super) fn verdict(report: &Report) -> String {
    if has_blockers(report) {
        return "Blocked: the command line cannot run this move. Run it from the app, which can answer these.".to_owned();
    }
    match report.moves.len() {
        0 => "Nothing to move: every object is already in the target, held out, or in the Bin."
            .to_owned(),
        count => format!(
            "Ready: {} to move. Run the same command with --confirm {count} in place of --dry-run to copy them.",
            count_of(count, "object")
        ),
    }
}

/// What blocks the run, with the detail for each kind.
pub(super) fn blockers_text(report: &Report) -> Vec<String> {
    let mut lines = vec!["What blocks it:".to_owned()];
    if !report.duplicates.is_empty() {
        lines.push(format!(
            "  {} would duplicate an object already in the target (same name and type):",
            count_of(report.duplicates.len(), "moved object")
        ));
        lines.extend(report.duplicates.iter().map(|line| {
            format!(
                "    {} [{}]: {} existing",
                line.name, line.type_key, line.existing
            )
        }));
    }
    if !report.schema.is_empty() {
        lines.push(format!(
            "  {} the target must create first:",
            count_of(report.schema.len(), "schema step")
        ));
        lines.extend(report.schema.iter().map(|line| format!("    {line}")));
    }
    lines
}

/// "1 object" or "2 objects".
pub(super) fn count_of(count: usize, singular: &str) -> String {
    if count == 1 {
        format!("{count} {singular}")
    } else {
        format!("{count} {singular}s")
    }
}

/// The moved objects as a table: name, type, why, and the id when asked.
pub(crate) fn moves_table(moves: &[MoveLine], show_ids: bool) -> Vec<String> {
    let objects: Vec<[String; 4]> = moves
        .iter()
        .map(|line| {
            [
                line.name.clone(),
                line.type_key.clone(),
                line.id.clone(),
                line.reason.clone(),
            ]
        })
        .collect();
    object_table(&objects, show_ids)
}

pub(super) fn reused_table(reused: &[ReusedLine], show_ids: bool) -> Vec<String> {
    let objects: Vec<[String; 4]> = reused
        .iter()
        .map(|line| {
            [
                line.name.clone(),
                "file".to_owned(),
                line.id.clone(),
                "same contents as a file in the target".to_owned(),
            ]
        })
        .collect();
    object_table(&objects, show_ids)
}

pub(super) fn held_table(held: &[HeldLine], show_ids: bool) -> Vec<String> {
    let objects: Vec<[String; 4]> = held
        .iter()
        .map(|line| {
            [
                line.name.clone(),
                line.type_key.clone(),
                line.id.clone(),
                line.reason.clone(),
            ]
        })
        .collect();
    object_table(&objects, show_ids)
}

/// Rows of (name, type, id, why). The id column is left out unless `show_ids`.
pub(super) fn object_table(objects: &[[String; 4]], show_ids: bool) -> Vec<String> {
    let mut header = vec!["NAME", "TYPE"];
    if show_ids {
        header.push("ID");
    }
    header.push("WHY");
    let rows: Vec<Vec<String>> = objects
        .iter()
        .map(|[name, type_key, id, why]| {
            let mut row = vec![name.clone(), type_key.clone()];
            if show_ids {
                row.push(id.clone());
            }
            row.push(why.clone());
            row
        })
        .collect();
    table(&header, &rows)
}

/// A table: the header and one row each, columns aligned, two spaces apart,
/// indented two spaces. The last column is not padded.
pub(super) fn table(header: &[&str], rows: &[Vec<String>]) -> Vec<String> {
    let mut all: Vec<Vec<String>> = vec![header.iter().map(|cell| (*cell).to_owned()).collect()];
    all.extend(rows.iter().cloned());
    let widths: Vec<usize> = (0..header.len())
        .map(|col| {
            all.iter()
                .map(|row| row[col].chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    all.iter()
        .map(|row| {
            let last = row.len() - 1;
            let cells: Vec<String> = row
                .iter()
                .enumerate()
                .map(|(col, cell)| {
                    if col == last {
                        cell.clone()
                    } else {
                        format!("{cell:<width$}", width = widths[col])
                    }
                })
                .collect();
            format!("  {}", cells.join("  ")).trim_end().to_owned()
        })
        .collect()
}

/// The notes: skipped ids-file rows, and the objects the copy leaves alone.
/// Empty when there is nothing to note.
pub(super) fn notes_text(report: &Report, show_ids: bool) -> Vec<String> {
    let mut lines = Vec::new();
    if report.skipped_other_space > 0 {
        lines.push(format!(
            "Skipped {} ids-file rows of other spaces; only the source's ids are used.",
            report.skipped_other_space
        ));
    }
    note_ids(
        &mut lines,
        "Already in the target",
        &report.already_in_target,
        show_ids,
    );
    note_ids(
        &mut lines,
        "In the source Bin, not moved",
        &report.in_bin,
        show_ids,
    );
    note_ids(
        &mut lines,
        "Links to objects no space can read, kept as plain text",
        &report.dropped,
        show_ids,
    );
    lines
}

/// One note with a count, and the ids after it when asked. Nothing if none.
pub(super) fn note_ids(lines: &mut Vec<String>, label: &str, ids: &[String], show_ids: bool) {
    if ids.is_empty() {
        return;
    }
    let detail = if show_ids {
        format!(": {}", ids.join(", "))
    } else {
        String::new()
    };
    lines.push(format!("{label}: {}{detail}", ids.len()));
}
