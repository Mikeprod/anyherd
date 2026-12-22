use super::*;

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

use anyherd_core::plan::Via;

use crate::copy_flow::{progress_text, BinReference, CopyAction, CopyScreen, CopyStage};

use crate::diff;

pub(super) fn render_copy(frame: &mut Frame, area: Rect, screen: &CopyScreen) {
    let lines = copy_lines(screen);
    // The lines, the border, and a few spare rows for text that wraps.
    let height = (lines.len() as u16 + 2 + 3).min(area.height);
    let rect = centered(area, 76, height);
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(" Copy / Move ")),
        rect,
    );
    render_default_dialog(frame, area, &screen.defaults, &screen.default_answers);
}

/// How many duplicates the copy screen lists before it says how many more there are.
pub(super) const DUPLICATES_SHOWN: usize = 4;

/// How many Bin objects the copy screen names before it counts the rest.
pub(super) const BIN_NAMES_SHOWN: usize = 3;

/// The references from copies to Bin objects, under a header, the first few and
/// then a count. A mention is kept as plain text in the copy, and a link is not
/// kept; the user sees both before the run.
pub(super) fn bin_reference_lines(
    header: &str,
    references: &[&BinReference],
    style: Style,
) -> Vec<Line<'static>> {
    if references.is_empty() {
        return vec![];
    }
    let mut lines = vec![Line::styled(header.to_owned(), style)];
    for reference in references.iter().take(BIN_NAMES_SHOWN) {
        let text = match reference.via {
            Via::Mention => format!("  {} mentions {}", reference.from, reference.to),
            _ => format!(
                "  {} links to {} ({})",
                reference.from, reference.to, reference.via
            ),
        };
        lines.push(Line::styled(text, style));
    }
    if references.len() > BIN_NAMES_SHOWN {
        let more = references.len() - BIN_NAMES_SHOWN;
        lines.push(Line::styled(format!("  and {more} more"), style));
    }
    lines
}

/// What the copy screen says about the originals, for the chosen action. Move says
/// nothing: the Move choice is already explained in the docs and on the review. Until
/// the user chooses, the screen asks for a choice.
fn original_text(action: Option<CopyAction>) -> Option<&'static str> {
    match action {
        Some(CopyAction::Move) => None,
        Some(CopyAction::MoveForGood) => Some(
            "Move for good: the originals are DELETED permanently after every copy verifies. They cannot be restored from the Bin.",
        ),
        Some(CopyAction::Copy) => Some("Copy: the originals are not deleted."),
        None => Some("Choose one of the three above. Nothing runs until you choose."),
    }
}

/// The three choices for the originals, each with its key, on one row. The chosen
/// one is highlighted; until a choice is made, none is.
pub(super) fn choice_line(action: Option<CopyAction>) -> Line<'static> {
    let options = [
        (CopyAction::Move, "[m] Move and bin"),
        (CopyAction::Copy, "[k] Copy"),
        (CopyAction::MoveForGood, "[P] Move for good"),
    ];
    let items: Vec<(&str, bool, bool)> = options
        .into_iter()
        .map(|(option, label)| (label, action == Some(option), true))
        .collect();
    option_line(&items)
}

/// One row of choices, each `(label, chosen, available)`. The chosen one is
/// highlighted; an unavailable one is greyed out.
pub(super) fn option_line(items: &[(&str, bool, bool)]) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for &(label, chosen, available) in items {
        let style = if chosen {
            Style::new()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else if available {
            Style::new().add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(Color::DarkGray)
        };
        spans.push(Span::styled(format!(" {label} "), style));
        spans.push(Span::raw(" "));
    }
    Line::from(spans)
}

/// The Bin objects that are not copied, under a header: every name, one to a line.
pub(super) fn bin_name_lines(names: &[String], style: Style) -> Vec<Line<'static>> {
    let mut lines = vec![Line::styled("In the Bin, not copied:".to_owned(), style)];
    lines.extend(
        names
            .iter()
            .map(|name| Line::styled(format!("  {name}"), style)),
    );
    lines
}

pub(super) fn copy_lines(screen: &CopyScreen) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let red = Style::new().fg(Color::Red);
    let count = screen.plan.copy_count();
    // Bin links are in `dropped` too, so they are taken out of the drop count.
    let dropped = screen
        .plan
        .dropped
        .iter()
        .filter(|id| !screen.plan.in_bin.contains(id))
        .count();
    let mut lines = vec![
        Line::from(format!(
            "Copy {count} objects from {} to {}. Every copy is logged.",
            screen.source_name, screen.target_name
        )),
        choice_line(screen.action),
        Line::styled(
            format!(
                "Links dropped: {dropped}. Dependencies kept in the source: {}.",
                screen.plan.references.len()
            ),
            dim,
        ),
    ];
    lines.extend(bin_name_lines(&screen.bin_names, dim));
    let (mentions, links): (Vec<&BinReference>, Vec<&BinReference>) = screen
        .bin_references
        .iter()
        .partition(|reference| reference.via == Via::Mention);
    lines.extend(bin_reference_lines(
        "Mentions of Bin objects, kept as plain text in the copy:",
        &mentions,
        dim,
    ));
    lines.extend(bin_reference_lines(
        "Links to Bin objects, not kept in the copy:",
        &links,
        dim,
    ));
    lines.extend(original_text(screen.action).map(|text| Line::styled(text, dim)));
    lines.push(Line::from(""));
    if !screen.held.is_empty() {
        let names: Vec<String> = screen
            .held
            .iter()
            .map(|object| format!("{} ({})", object.name, object.type_key))
            .collect();
        lines.push(Line::styled(
            format!("Held out, not copied: {}.", names.join(", ")),
            red,
        ));
    }
    lines.extend(stage_lines(screen, count));
    lines
}

/// The lines for the screen's stage: the check, the confirmation prompt, or the progress.
fn stage_lines(screen: &CopyScreen, count: usize) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let red = Style::new().fg(Color::Red);
    let mut lines = Vec::new();
    match &screen.stage {
        CopyStage::Checking => lines.push(Line::styled(
            format!(
                "Checking {} for objects with the same names, please wait.",
                screen.target_name
            ),
            dim,
        )),
        CopyStage::Ready {
            typed,
            error,
            duplicates,
            confirmed,
            compare,
        } => {
            if let Some(action) = screen.action {
                lines.push(Line::from(format!(
                    "Type {count} to {} and press enter.",
                    action.verb()
                )));
                lines.push(Line::from(format!("> {typed}_")));
            } else {
                lines.push(Line::styled(
                    "Choose m, k or P first. Then type the number of objects.",
                    Style::new().fg(Color::Yellow),
                ));
            }
            if let Some(error) = error {
                lines.push(Line::styled(error.clone(), red));
            }
            lines.extend(template_lines(&screen.templates, &screen.as_new));
            lines.extend(default_lines(&screen.defaults, &screen.default_answers));
            lines.extend(reused_lines(&screen.reused_files));
            lines.extend(duplicate_lines(duplicates, *confirmed, *compare));
        }
        CopyStage::Running => {
            lines.push(Line::from(progress_text(screen.done, count)));
            lines.push(Line::styled("Copying, please wait.", dim));
        }
    }
    lines
}

/// The moved files the target already holds with the same bytes. They are not asked
/// about: each row says it is held. Empty when there are none (ADR-0037).
pub(super) fn reused_lines(reused: &[anyherd_move::ReusedFile]) -> Vec<Line<'static>> {
    let yellow = Style::new().fg(Color::Yellow);
    let mut lines: Vec<Line<'static>> = reused
        .iter()
        .take(DUPLICATES_SHOWN)
        .map(|file| {
            Line::styled(
                format!("{} (file): held since it already exists", file.name),
                yellow,
            )
        })
        .collect();
    if reused.len() > DUPLICATES_SHOWN {
        lines.push(Line::styled(
            format!("  and {} more", reused.len() - DUPLICATES_SHOWN),
            Style::new().fg(Color::DarkGray),
        ));
    }
    lines
}

/// The moved objects that would be a second copy of an object in the target, and
/// the keys that answer them. With `compare`, what differs from each object they
/// would sit beside. Empty when there are none.
pub(super) fn duplicate_lines(
    duplicates: &[anyherd_move::Duplicate],
    confirmed: bool,
    compare: bool,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    if duplicates.is_empty() {
        return vec![];
    }
    let mut lines = vec![Line::styled(
        "Same name already in the target:",
        Style::new().fg(Color::Yellow),
    )];
    for duplicate in duplicates.iter().take(DUPLICATES_SHOWN) {
        lines.push(Line::from(format!(
            "  {} ({}): {} there",
            duplicate.name,
            duplicate.type_key,
            duplicate.existing.len()
        )));
    }
    if duplicates.len() > DUPLICATES_SHOWN {
        lines.push(Line::styled(
            format!("  and {} more", duplicates.len() - DUPLICATES_SHOWN),
            dim,
        ));
    }
    if compare {
        lines.extend(comparison_lines(duplicates));
    }
    let answer = match (confirmed, compare) {
        (true, _) => "Copying them anyway (c).",
        (false, true) => "c copies them anyway, h holds them out, v hides the comparison.",
        (false, false) => "c copies them anyway, h holds them out, v compares them.",
    };
    lines.push(Line::styled(answer, dim));
    lines
}

/// How many comparison lines the copy screen shows before it says there are more.
pub(super) const COMPARE_LINES: usize = 16;

/// Each duplicate against each object it matches: the values the move sets that
/// differ, and the body lines that differ. Equal bodies are said so.
pub(super) fn comparison_lines(duplicates: &[anyherd_move::Duplicate]) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let red = Style::new().fg(Color::Red);
    let mut lines = Vec::new();
    for duplicate in duplicates.iter().take(DUPLICATES_SHOWN) {
        let total = duplicate.existing.len();
        for (index, existing) in duplicate.existing.iter().enumerate() {
            lines.push(Line::styled(
                format!(
                    "{}: moved vs existing {} of {total}",
                    duplicate.name,
                    index + 1
                ),
                Style::new().fg(Color::Yellow),
            ));
            for (key, moved) in &duplicate.values {
                let text = match existing.values.get(key) {
                    Some(there) if there == moved => format!("  {key}: {moved} (same)"),
                    Some(there) => format!("  {key}: moved {moved}, there {there}"),
                    None => format!("  {key}: moved {moved}, not set there"),
                };
                lines.push(Line::styled(fit(&text), red));
            }
            lines.extend(contents_lines(duplicate, existing));
        }
    }
    if lines.len() > COMPARE_LINES {
        lines.truncate(COMPARE_LINES);
        lines.push(Line::styled("  more differences are not shown", dim));
    }
    lines
}

/// The comparison of a duplicate with one object it matches. A file has no body to
/// compare; a same-named file here has other bytes, since same-bytes files are reused.
fn contents_lines(
    duplicate: &anyherd_move::Duplicate,
    existing: &anyherd_move::Candidate,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let green = Style::new().fg(Color::Green);
    let red = Style::new().fg(Color::Red);
    if duplicate.type_key == "file" {
        return vec![Line::styled(
            "  contents: other bytes than the moved file",
            red,
        )];
    }
    let changes: Vec<String> = diff::lines(&duplicate.body, &existing.body)
        .into_iter()
        .filter_map(|line| match line {
            diff::DiffLine::Same(_) => None,
            diff::DiffLine::Moved(text) => Some(format!("  + {text}")),
            diff::DiffLine::There(text) => Some(format!("  - {text}")),
        })
        .collect();
    if changes.is_empty() {
        return vec![Line::styled("  body: the same", dim)];
    }
    changes
        .into_iter()
        .map(|change| {
            let style = if change.starts_with("  +") {
                green
            } else {
                red
            };
            Line::styled(fit(&change), style)
        })
        .collect()
}

/// The default the copy screen asks about: the target's current default for the type,
/// and the moved template that would replace it. Once every default is answered, one
/// line per default says what was kept or replaced. Empty when there are none.
pub(super) fn default_lines(
    conflicts: &[anyherd_move::DefaultConflict],
    answers: &[anyherd_move::DefaultDecision],
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let green = Style::new().fg(Color::Green);
    let answer_of = |conflict: &anyherd_move::DefaultConflict| {
        answers
            .iter()
            .find(|answer| answer.source == conflict.source)
    };
    // While a default is pending, its question is in the dialog (`default_dialog_lines`),
    // so the list shows nothing for it here.
    if conflicts
        .iter()
        .any(|conflict| answer_of(conflict).is_none())
    {
        return vec![];
    }
    conflicts
        .iter()
        .filter_map(|conflict| {
            let answer = answer_of(conflict)?;
            Some(if answer.replace {
                Line::styled(
                    format!(
                        "Default {}: {:?} is the default now (y).",
                        conflict.type_key, conflict.name
                    ),
                    green,
                )
            } else {
                Line::styled(
                    format!(
                        "Default {}: the target keeps {:?} (n).",
                        conflict.type_key, conflict.current_name
                    ),
                    dim,
                )
            })
        })
        .collect()
}

/// The first default that waits for its answer, if any: the one the dialog asks about.
pub(super) fn pending_default_conflict<'a>(
    conflicts: &'a [anyherd_move::DefaultConflict],
    answers: &[anyherd_move::DefaultDecision],
) -> Option<&'a anyherd_move::DefaultConflict> {
    conflicts.iter().find(|conflict| {
        !answers
            .iter()
            .any(|answer| answer.source == conflict.source)
    })
}

/// The dialog for a default that waits for its answer: the whole question, wrapped,
/// with what `y` and `n` do. `open` counts the defaults still to answer, this one
/// included. Nothing is cut to the width.
pub(super) fn default_dialog_lines(
    conflict: &anyherd_move::DefaultConflict,
    open: usize,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let yellow = Style::new().fg(Color::Yellow);
    let mut lines = vec![
        Line::styled(
            format!(
                "The {} type already has the default template {:?}.",
                conflict.type_key, conflict.current_name
            ),
            yellow,
        ),
        Line::from(format!("Make {:?} the default instead?", conflict.name)),
        Line::from(""),
        Line::styled(
            format!(
                "y  makes {:?} the default. {:?} stops being one.",
                conflict.name, conflict.current_name
            ),
            dim,
        ),
        Line::styled(
            format!("n  keeps {:?} as the default.", conflict.current_name),
            dim,
        ),
        Line::styled("esc  leaves the copy screen, and nothing runs.", dim),
    ];
    if open > 1 {
        lines.push(Line::styled(
            format!("{} more defaults to answer after this one.", open - 1),
            dim,
        ));
    }
    lines
}

/// Draws the default dialog over the copy screen, while a default waits for its answer.
pub(super) fn render_default_dialog(
    frame: &mut Frame,
    area: Rect,
    conflicts: &[anyherd_move::DefaultConflict],
    answers: &[anyherd_move::DefaultDecision],
) {
    let Some(conflict) = pending_default_conflict(conflicts, answers) else {
        return;
    };
    let open = conflicts
        .iter()
        .filter(|conflict| {
            !answers
                .iter()
                .any(|answer| answer.source == conflict.source)
        })
        .count();
    let lines = default_dialog_lines(conflict, open);
    // The lines, the border, and a few spare rows for text that wraps.
    let height = (lines.len() as u16 + 2 + 3).min(area.height);
    let rect = centered(area, 64, height);
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(" Default template ")),
        rect,
    );
}

/// How many lines of a template's body difference the copy screen shows.
pub(super) const TEMPLATE_LINES: usize = 12;

/// The template the copy screen asks about: the lines that differ between its body
/// and the target's, the values that differ, and the keys that answer it. Once every
/// template is answered, one line per template says so. Empty when there are none.
pub(super) fn template_lines(
    conflicts: &[anyherd_move::TemplateConflict],
    as_new: &[anyherd_core::ObjectId],
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let green = Style::new().fg(Color::Green);
    let red = Style::new().fg(Color::Red);
    let Some(pending) = conflicts
        .iter()
        .find(|conflict| !as_new.contains(&conflict.source))
    else {
        return conflicts
            .iter()
            .map(|conflict| {
                Line::styled(
                    format!("Template {:?}: copied as a new one (m).", conflict.name),
                    green,
                )
            })
            .collect();
    };
    let mut lines = vec![Line::styled(
        format!(
            "Template {:?} ({}) is in the target with other content:",
            pending.name, pending.type_key
        ),
        Style::new().fg(Color::Yellow),
    )];
    lines.extend(template_body_lines(&pending.moved, &pending.there));
    for value in &pending.values {
        let there = value
            .there
            .as_ref()
            .map_or_else(|| "not set".to_owned(), ToString::to_string);
        lines.push(Line::styled(
            fit(&format!(
                "  {}: moved {}, there {there}",
                value.key, value.moved
            )),
            red,
        ));
    }
    let open = conflicts
        .iter()
        .filter(|conflict| !as_new.contains(&conflict.source))
        .count();
    if open > 1 {
        lines.push(Line::styled(
            format!("  {} more templates to answer after this one", open - 1),
            dim,
        ));
    }
    lines.push(Line::styled(
        "m copies the source template as a new one. d drops it: the object is copied without its template link.",
        dim,
    ));
    lines
}

/// The lines that differ between the moved body and the target's, at most `TEMPLATE_LINES`
/// of them. A body that is the same is said so.
fn template_body_lines(moved: &str, there: &str) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let green = Style::new().fg(Color::Green);
    let red = Style::new().fg(Color::Red);
    let changes: Vec<Line<'static>> = diff::lines(moved, there)
        .into_iter()
        .filter_map(|line| match line {
            diff::DiffLine::Same(_) => None,
            diff::DiffLine::Moved(text) => Some(Line::styled(fit(&format!("  + {text}")), green)),
            diff::DiffLine::There(text) => Some(Line::styled(fit(&format!("  - {text}")), red)),
        })
        .collect();
    if changes.is_empty() {
        return vec![Line::styled("  body: the same", dim)];
    }
    changes.into_iter().take(TEMPLATE_LINES).collect()
}
