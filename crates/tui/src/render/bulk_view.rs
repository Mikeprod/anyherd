use super::*;

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

use anyterm_core::{Property, SetPlan};

use crate::bulk::{choice_rows, objects_word, Row};

use crate::state::{AppState, BulkEdit, BulkStage};

/// The property edit: a prompt, a progress line, or the dry run with its typed confirm.
pub(super) fn render_bulk(frame: &mut Frame, area: Rect, state: &AppState, edit: &BulkEdit) {
    let lines = bulk_lines(state, edit);
    let height = (lines.len() as u16 + 2).min(area.height);
    let rect = centered(area, 72, height);
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(" Set property ")),
        rect,
    );
}

pub(super) fn bulk_lines(state: &AppState, edit: &BulkEdit) -> Vec<Line<'static>> {
    let count = edit.targets.len();
    match &edit.stage {
        BulkStage::Loading => vec![Line::from(format!(
            "Looking up the properties of {}...",
            objects_word(count)
        ))],
        BulkStage::Choosing {
            on_type,
            everything,
            expanded,
            cursor,
            message,
        } => choosing_lines(
            count,
            on_type,
            everything,
            *expanded,
            *cursor,
            message.as_deref(),
        ),
        BulkStage::Value {
            property,
            draft,
            error,
        } => value_lines(count, property, draft, error.as_deref()),
        BulkStage::Reading { .. } => vec![Line::from(format!(
            "Reading the current values of {}...",
            objects_word(count)
        ))],
        BulkStage::Preview { plan, typed, error } => {
            preview_lines_of_bulk(state, plan, typed, error.as_deref())
        }
        BulkStage::Writing { key, total } => {
            vec![Line::from(format!(
                "Writing {key} on {}...",
                objects_word(*total)
            ))]
        }
    }
}

/// The value stage: the property being set, the typed value, and any refusal.
fn value_lines(
    count: usize,
    property: &Property,
    draft: &str,
    error: Option<&str>,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines = vec![
        Line::from(format!(
            "Set {} ({}) on {}.",
            property.name,
            property.format,
            objects_word(count)
        )),
        Line::from(format!("Value: {draft}_")),
    ];
    lines.extend(error_line(error));
    lines.push(Line::styled("enter previews the change   esc cancels", dim));
    lines
}

/// The dry run: how many objects will change, the rows, and the number to type.
fn preview_lines_of_bulk(
    state: &AppState,
    plan: &SetPlan,
    typed: &str,
    error: Option<&str>,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines = vec![
        Line::styled(
            format!(
                "Preview: {} of {} objects will change. Nothing is written yet.",
                plan.writes().len(),
                plan.rows.len()
            ),
            Style::new().add_modifier(Modifier::BOLD),
        ),
        Line::from(format!("{} = {}", plan.key, plan.value)),
    ];
    lines.extend(preview_rows(state, plan));
    lines.push(Line::from(format!(
        "Type {} and press enter to write: {typed}_",
        plan.writes().len()
    )));
    lines.extend(error_line(error));
    lines.push(Line::styled("esc cancels", dim));
    lines
}

/// The picker: the rows, the cursor on one of them, any message, and the keys.
pub(super) fn choosing_lines(
    count: usize,
    on_type: &[Property],
    everything: &[Property],
    expanded: bool,
    cursor: usize,
    message: Option<&str>,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines = vec![Line::from(format!(
        "Choose a property for {}:",
        objects_word(count)
    ))];
    for (index, row) in choice_rows(on_type, everything, expanded)
        .iter()
        .enumerate()
    {
        let (text, row_style) = match row {
            Row::Pick(property) => (
                format!("{} ({})", property.name, property.format),
                Style::new(),
            ),
            Row::Off(property) => (
                format!("{} ({}), not on this type", property.name, property.format),
                dim,
            ),
            Row::Toggle { expanded: true } => (
                "Hide the properties not on this type".to_owned(),
                Style::new(),
            ),
            Row::Toggle { expanded: false } => (
                format!(
                    "Show all {} writable properties of this space",
                    everything.len()
                ),
                Style::new(),
            ),
        };
        let (mark, style) = if index == cursor {
            ("> ", row_style.add_modifier(Modifier::REVERSED))
        } else {
            ("  ", row_style)
        };
        lines.push(Line::styled(format!("{mark}{text}"), style));
    }
    if let Some(message) = message {
        lines.push(Line::styled(
            message.to_owned(),
            Style::new().fg(Color::Red),
        ));
    }
    lines.push(Line::styled("j/k move   enter choose   esc cancels", dim));
    lines
}

pub(super) fn preview_rows(state: &AppState, plan: &SetPlan) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = plan
        .rows
        .iter()
        .take(PREVIEW_ROWS)
        .map(|row| {
            let name = object_label(state, &row.id);
            let from = row
                .from
                .as_ref()
                .map_or("(not set)".to_owned(), ToString::to_string);
            if row.changes {
                Line::from(format!("  {name}: {from} -> {}", plan.value))
            } else {
                Line::styled(
                    format!("  {name}: already {}", plan.value),
                    Style::new().fg(Color::DarkGray),
                )
            }
        })
        .collect();
    let hidden = plan.rows.len().saturating_sub(PREVIEW_ROWS);
    if hidden > 0 {
        lines.push(Line::styled(
            format!("  ... and {hidden} more"),
            Style::new().fg(Color::DarkGray),
        ));
    }
    lines
}
