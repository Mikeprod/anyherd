use super::*;

use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::Line,
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

use anyterm_core::schema::SchemaStep;

use crate::schema_flow::{
    creation_count, creation_names, held_objects, SchemaScreen, Stage, TypeSteps,
};

use crate::state::AppState;

pub(super) fn render_schema(
    frame: &mut Frame,
    area: Rect,
    state: &AppState,
    screen: &SchemaScreen,
) {
    let lines = schema_lines(state, screen);
    let height = (lines.len() as u16 + 2).min(area.height);
    let rect = centered(area, 76, height);
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(" Create in target ")),
        rect,
    );
}

pub(super) fn schema_lines(state: &AppState, screen: &SchemaScreen) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines = vec![Line::from(format!(
        "to {}   from {}",
        space_label(state, &screen.target),
        space_label(state, &screen.source)
    ))];
    lines.push(Line::raw(""));
    match &screen.stage {
        Stage::Loading => lines.push(Line::styled(
            "reading the types and properties   esc cancels",
            dim,
        )),
        Stage::Applying { total, .. } => lines.push(Line::styled(
            format!("creating {total} in the target. Nothing else is accepted until it ends"),
            dim,
        )),
        Stage::Ready {
            types,
            typed,
            approved,
            error,
        } => lines.extend(ready_lines(
            state,
            types,
            typed,
            *approved,
            error.as_deref(),
        )),
    }
    lines
}

/// The stage where each type is checked and the creations are typed and approved one by one.
fn ready_lines(
    state: &AppState,
    types: &[TypeSteps],
    typed: &str,
    approved: usize,
    error: Option<&str>,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let red = Style::new().fg(Color::Red);
    let mut lines = vec![Line::from(
        "Before copying, the target must have each type and property the move uses.",
    )];
    lines.extend(type_lines(types));
    let held = state
        .review
        .as_ref()
        .map(|review| held_objects(review, types))
        .unwrap_or_default();
    if !held.is_empty() {
        let names: Vec<String> = held.iter().map(|object| object.name.clone()).collect();
        lines.push(Line::styled(
            format!("Held out of this move, not copied: {}.", names.join(", ")),
            red,
        ));
    }
    lines.push(Line::raw(""));
    if let Some(error) = error {
        lines.push(Line::styled(error.to_owned(), red));
    }
    let total = creation_count(types);
    if total == 0 {
        lines.push(Line::from(
            "Nothing to create. Press Enter to continue, Esc to close.",
        ));
    } else {
        let names = creation_names(types);
        let next = names.get(approved).map(String::as_str).unwrap_or("");
        lines.push(Line::from(format!(
            "Type each key in order and press enter. Next: {next} ({approved} of {total} approved)."
        )));
        lines.push(Line::from(format!("> {typed}_")));
        lines.push(Line::styled("esc cancels", dim));
    }
    lines
}

/// One block per type: its refusal, that it is already there, or the steps to create it.
fn type_lines(types: &[TypeSteps]) -> Vec<Line<'static>> {
    let red = Style::new().fg(Color::Red);
    let mut lines = Vec::new();
    for ty in types {
        match &ty.result {
            Err(reason) => lines.push(Line::styled(
                format!(
                    "{}: held out of this move, not created: {reason}",
                    ty.type_key
                ),
                red,
            )),
            Ok(steps) if steps.is_empty() => lines.push(Line::from(format!(
                "{}: already in the target, nothing to create",
                ty.type_key
            ))),
            Ok(steps) => {
                lines.push(Line::from(format!(
                    "{}: missing in the target, these will be created:",
                    ty.type_key
                )));
                for step in steps {
                    lines.push(Line::from(format!("  {}", step_label(step))));
                }
            }
        }
    }
    lines
}

pub(super) fn step_label(step: &SchemaStep) -> String {
    match step {
        SchemaStep::CreateProperty { key, format } => format!("create property {key} ({format})"),
        SchemaStep::AddProperty {
            type_key,
            key,
            format,
            ..
        } => {
            format!("add property {key} ({format}) to {type_key}")
        }
        SchemaStep::CreateType {
            key, properties, ..
        } => {
            format!(
                "create type {key} with {} propert{}",
                properties.len(),
                if properties.len() == 1 { "y" } else { "ies" }
            )
        }
    }
}
