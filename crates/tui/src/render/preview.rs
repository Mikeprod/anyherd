use super::*;

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
    Frame,
};

use crate::markdown;

use anyherd_core::ObjectSummary;

use crate::state::{AppState, Detail, Load, Pane, Related};

/// Rows of the dry run listed before the rest are summarised.
pub(super) const PREVIEW_ROWS: usize = 8;

pub(super) fn render_preview(frame: &mut Frame, area: Rect, state: &AppState) {
    let block = pane_block("Preview", state.focus == Pane::Preview);
    let lines = preview_lines(state);
    let inner = block.inner(area);
    let top = clamped_scroll(&lines, state.preview_scroll, inner.width, inner.height);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((top, 0))
            .block(block),
        area,
    );
}

/// The most the preview can scroll on the screen in `state.screen`: the rows its
/// text takes beyond the pane's height, at the pane's width.
pub fn preview_top_limit(state: &AppState) -> usize {
    let inner = preview_inner(state, state.screen);
    wrapped_rows(&preview_lines(state), inner.width).saturating_sub(usize::from(inner.height))
}

/// The first row to draw: the scroll asked for, but no further than the last
/// row fills the pane.
pub(super) fn clamped_scroll(lines: &[Line], asked: usize, width: u16, height: u16) -> u16 {
    let longest_top = wrapped_rows(lines, width).saturating_sub(usize::from(height));
    u16::try_from(asked.min(longest_top)).unwrap_or(u16::MAX)
}

/// Spare rows added to the estimate, so the last row of the text is never cut off
/// when the wrap takes more rows than the width alone predicts. The spare shows as
/// an empty row at the bottom.
const SPARE_ROWS: usize = 1;

/// The rows the lines take once wrapped to `width`, plus `SPARE_ROWS`.
fn wrapped_rows(lines: &[Line], width: u16) -> usize {
    let width = usize::from(width.max(1));
    let rows: usize = lines
        .iter()
        .map(|line| wrapped_text_rows(&line_text(line), width))
        .sum();
    rows + SPARE_ROWS
}

fn line_text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

/// The rows one line of text takes at `width`, breaking after spaces the way the
/// pane's word wrap does: a word moves to the next row whole, and only a word wider
/// than a row is broken inside. An empty line still takes one row.
fn wrapped_text_rows(text: &str, width: usize) -> usize {
    let mut rows = 1;
    let mut used = 0;
    for token in text.split_inclusive(' ') {
        let len = token.chars().count();
        if used + len <= width {
            used += len;
            continue;
        }
        if used > 0 {
            rows += 1;
            used = 0;
        }
        for _ in 0..len {
            if used == width {
                rows += 1;
                used = 0;
            }
            used += 1;
        }
    }
    rows
}

/// The done state of a task: "Done:" and the `[x]` or `[ ]` box the object list uses.
pub(super) fn done_line(done: bool) -> Line<'static> {
    let mark = if done { "[x]" } else { "[ ]" };
    Line::from(format!("Done: {mark}"))
}

/// The type of the object, and its id once the detail is read.
fn type_line(object: &ObjectSummary, detail: &Load<Detail>) -> Line<'static> {
    let id = match detail.ready() {
        Some(detail) => format!("  ·  id {}", detail.type_id.as_deref().unwrap_or("unknown")),
        None => String::new(),
    };
    labelled_line("Type", format!("{}{id}", object.type_key))
}

fn property_keys_line(keys: &[String]) -> Line<'static> {
    let text = if keys.is_empty() {
        "none".to_owned()
    } else {
        keys.join(", ")
    };
    labelled_line("Property keys", text)
}

/// A header line of the preview: a dim label and its text.
fn labelled_line(label: &str, text: String) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label}: "), Style::new().fg(Color::DarkGray)),
        Span::raw(text),
    ])
}

/// The name of a related object, with its id when the ids view is on.
fn related_text(object: &Related, show_ids: bool) -> String {
    let name = display_name(&object.name, "(untitled)");
    if show_ids {
        format!("{name} ({})", object.id)
    } else {
        name.to_string()
    }
}

/// One header line of the preview: a label and the names of the related objects,
/// or "none" when there are none.
fn relation_line(label: &str, related: &[Related], show_ids: bool) -> Line<'static> {
    let text = if related.is_empty() {
        "none".to_owned()
    } else {
        related
            .iter()
            .map(|object| related_text(object, show_ids))
            .collect::<Vec<_>>()
            .join(", ")
    };
    labelled_line(label, text)
}

pub(super) fn preview_lines(state: &AppState) -> Vec<Line<'static>> {
    let Some(object) = state.selected_object() else {
        return vec![Line::from("Nothing selected")];
    };
    let mut lines = vec![Line::styled(
        display_name(&state.object_name(object), "(untitled)"),
        Style::new().add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
    )];
    if state.show_ids {
        lines.push(Line::styled(
            format!("{}  ·  space {}", object.id, object.space),
            Style::new().fg(Color::DarkGray),
        ));
        lines.push(type_line(object, &state.detail));
    }
    lines.push(Line::from(""));
    lines.extend(detail_lines(object, &state.detail, state.show_ids));
    lines
}

/// The part of the preview under the header, for the state the detail is in.
fn detail_lines(
    object: &ObjectSummary,
    detail: &Load<Detail>,
    show_ids: bool,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    match detail {
        Load::Idle => vec![],
        Load::Loading => vec![Line::from("Loading...")],
        Load::Failed(error) => vec![Line::styled(
            format!("error: {error}"),
            Style::new().fg(Color::Red),
        )],
        Load::Unavailable(_) if object.type_key == "file" => {
            vec![Line::styled("No preview available.", dim)]
        }
        Load::Unavailable(reason) => vec![
            Line::styled("No text preview for this object.", dim),
            Line::styled(
                format!("The server could not render it as text ({reason})."),
                dim,
            ),
        ],
        Load::Ready(detail) => ready_lines(object, detail, show_ids),
    }
}

/// The preview of a loaded object: its done state, its links, its description and its body.
fn ready_lines(object: &ObjectSummary, detail: &Detail, show_ids: bool) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines = Vec::new();
    if object.type_key == "task" {
        lines.push(done_line(detail.done));
    }
    if show_ids {
        lines.push(property_keys_line(&detail.property_keys));
    }
    lines.push(relation_line("Links to", &detail.links, show_ids));
    lines.push(relation_line("Linked from", &detail.backlinks, show_ids));
    lines.push(Line::from(""));
    if let Some(description) = &detail.description {
        lines.push(Line::from(vec![
            Span::styled("Description: ", dim),
            Span::styled(
                description.clone(),
                Style::new().fg(Color::Gray).add_modifier(Modifier::ITALIC),
            ),
        ]));
        lines.push(Line::from(""));
    }
    if detail.body.trim().is_empty() {
        lines.push(Line::styled("(no content)", dim));
    } else {
        lines.extend(markdown::render(&detail.body));
    }
    lines
}

#[cfg(test)]
mod wrap_tests {
    use super::wrapped_text_rows;

    #[test]
    fn words_move_to_the_next_row_whole() {
        // "aaaa bbbb " is 10 wide, so "cccc" does not fit beside "bbbb" at width 9.
        assert_eq!(wrapped_text_rows("aaaa bbbb cccc", 9), 2);
        assert_eq!(wrapped_text_rows("aaaa bbbb cccc", 14), 1);
    }

    #[test]
    fn a_word_wider_than_a_row_is_broken() {
        assert_eq!(wrapped_text_rows("abcdefghij", 4), 3);
    }

    #[test]
    fn an_empty_line_takes_one_row() {
        assert_eq!(wrapped_text_rows("", 10), 1);
    }
}
