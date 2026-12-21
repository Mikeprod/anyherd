use super::*;

use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

use anyterm_core::plan::{Decision, Via};

use crate::review::{Review, Row};

use crate::state::{AppState, UNTITLED};

use super::panes::{object_line, type_badge};

pub(super) fn render_review(frame: &mut Frame, area: Rect, state: &AppState, review: &Review) {
    let lines = review_lines(state, review);
    let height = (lines.len() as u16 + 2).min(area.height);
    let rect = centered(area, 100, height);
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(" Review move ")),
        rect,
    );
}

pub(super) fn review_lines(state: &AppState, review: &Review) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines = review_header(state, review);
    let rows = review.rows();
    if rows.is_empty() {
        lines.push(Line::styled("nothing left to decide", dim));
    }
    let answers: Vec<String> = rows.iter().map(|row| answer_text(review, row)).collect();
    let answer_width = answers
        .iter()
        .map(|answer| answer.chars().count())
        .chain(std::iter::once("Answer".len()))
        .max()
        .unwrap_or(0)
        .min(ANSWER_MAX_WIDTH);
    let name_width = TABLE_WIDTH
        - BADGE_WIDTH
        - answer_width
        - REASON_WIDTH
        - FROM_WIDTH
        - SUGGESTION_WIDTH
        - SEPARATORS;
    lines.push(Line::styled(column_header(name_width, answer_width), dim));
    for (index, (row, answer)) in rows.iter().zip(answers).enumerate() {
        let marker = if index == review.cursor() { ">" } else { " " };
        let in_bin = review.plan().in_bin.contains(&row.id);
        let name = fit(&row_label(state, row), name_width);
        let answer = fit(&answer, answer_width);
        let (reason, from) = row_reason(row);
        let reason = fit(&reason, REASON_WIDTH);
        let from = fit(&from, FROM_WIDTH);
        let suggestion = fit(&row_suggestion(row, in_bin), SUGGESTION_WIDTH);
        // Selected and Bin objects are fixed, so they are greyed out to set them apart.
        lines.push(if row.root || in_bin || row.in_target {
            let text = format!(
                "{marker}{}{name} {answer} {reason} {suggestion} {from}",
                plain_badge(&row.type_key)
            );
            Line::styled(text, dim)
        } else {
            // The answer stays white, whether or not the row has been answered yet.
            let mut line = object_line(marker, &row.type_key, &name, None, false);
            line.spans.push(Span::styled(
                format!(" {answer}"),
                Style::new().fg(Color::White),
            ));
            line.spans
                .push(Span::styled(format!(" {reason} {suggestion} {from}"), dim));
            line
        });
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        "M R D answer all undecided rows   U undo all answers   esc close",
        dim,
    ));
    lines
}

/// The spaces, the decision counts, the answers for the highlighted row, and a blank line above the rows.
fn review_header(state: &AppState, review: &Review) -> Vec<Line<'static>> {
    let counts = review.counts();
    vec![
        Line::from(format!(
            "to {}   from {}",
            space_label(state, &review.request().target),
            space_label(state, &review.plan().source)
        )),
        Line::from(format!(
            "move {}   already there {}   reference {}   drop {}",
            counts.to_move, counts.already_in_target, counts.references, counts.dropped,
        )),
        Line::from(format!(
            "in Bin {}   undecided {}   to fetch {}",
            counts.in_bin, counts.pending, counts.needs_fetch,
        )),
        decision_line(review),
        Line::raw(""),
    ]
}

/// The row's name, or the label the app knows the object by when the row has none.
fn row_label(state: &AppState, row: &Row) -> String {
    if !row.name.is_empty() {
        return row.name.clone();
    }
    state
        .labels
        .get(&row.id)
        .cloned()
        .unwrap_or_else(|| UNTITLED.to_owned())
}

/// The suggestion is shown only while the row is undecided. A template has none,
/// and the user decides it.
fn row_suggestion(row: &Row, in_bin: bool) -> String {
    match row.decision {
        None if !row.root && !in_bin && !row.in_target => {
            row.suggested.map_or("none", decision_label).to_owned()
        }
        _ => String::new(),
    }
}

/// Why the row is listed and the object it is linked from. Selected rows have neither.
fn row_reason(row: &Row) -> (String, String) {
    match (row.root, row.linked_from.as_deref()) {
        (false, Some(from)) => (reason_label(&row.via), from.to_owned()),
        _ => (String::new(), String::new()),
    }
}

/// The width of the table inside the 100-column popup, less its borders.
const TABLE_WIDTH: usize = 98;
/// The marker and the type badge in front of the object name.
const BADGE_WIDTH: usize = 5;
/// The longest answer: "in the Bin, not moved". The Answer column is no wider than
/// the longest answer on screen, up to this.
const ANSWER_MAX_WIDTH: usize = 21;
const REASON_WIDTH: usize = 18;
const FROM_WIDTH: usize = 18;
const SUGGESTION_WIDTH: usize = 10;
/// One space between each pair of the five columns after the badge.
const SEPARATORS: usize = 4;

/// The header above the rows: the badge and marker columns, then the five columns.
fn column_header(name_width: usize, answer_width: usize) -> String {
    format!(
        "     {} {} {} {} {}",
        fit("Object", name_width),
        fit("Answer", answer_width),
        fit("Reason", REASON_WIDTH),
        fit("Suggestion", SUGGESTION_WIDTH),
        fit("From", FROM_WIDTH)
    )
}

/// What the Answer column says for a row.
fn answer_text(review: &Review, row: &Row) -> String {
    let in_bin = review.plan().in_bin.contains(&row.id);
    if row.root {
        "selected".to_owned()
    } else if in_bin {
        "in the Bin, not moved".to_owned()
    } else if row.in_target {
        "already in the target, not moved".to_owned()
    } else {
        match row.decision {
            Some(decision) => decision_label(decision).to_owned(),
            None => "undecided".to_owned(),
        }
    }
}

/// Why a dependency is listed, as the link kinds the planner recorded. A property
/// link names its property.
fn reason_label(via: &[Via]) -> String {
    if via.is_empty() {
        return "linked".to_owned();
    }
    via.iter()
        .map(|via| match via {
            Via::Property(key) => format!("property {key}"),
            Via::Mention => "mention".to_owned(),
            Via::BodyLink => "link block".to_owned(),
            Via::FileBlock => "embedded file".to_owned(),
            Via::Member => "collection member".to_owned(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// `text` padded to `width` columns, or cut with an ellipsis when it is longer.
fn fit(text: &str, width: usize) -> String {
    let count = text.chars().count();
    if count <= width {
        format!("{text:<width$}")
    } else {
        let cut: String = text.chars().take(width - 1).collect();
        format!("{cut}…")
    }
}

/// The three answers for the highlighted row, on one row above the list. The
/// answer the row already has is highlighted. Reference is greyed out when the
/// row cannot keep one. Selected and Bin rows cannot be answered, so all three
/// are greyed out for them.
fn decision_line(review: &Review) -> Line<'static> {
    let row = review.highlighted();
    let fixed = match &row {
        None => true,
        Some(row) => row.root || row.in_target || review.plan().in_bin.contains(&row.id),
    };
    let chosen = |decision: Decision| {
        !fixed
            && row
                .as_ref()
                .is_some_and(|row| row.decision == Some(decision))
    };
    let may_reference = row.as_ref().is_some_and(|row| row.may_reference);
    let may_move = row.as_ref().is_some_and(|row| row.may_move);
    option_line(&[
        ("[m] Move", chosen(Decision::Move), !fixed && may_move),
        (
            "[r] Reference",
            chosen(Decision::Reference),
            !fixed && may_reference,
        ),
        ("[d] Drop", chosen(Decision::Drop), !fixed),
    ])
}

/// The badge text of a type without colour, as the Objects pane lays it out: `[N] `,
/// or four blanks for a type with no badge, so the names still line up.
fn plain_badge(type_key: &str) -> String {
    match type_badge(type_key) {
        Some((letter, _)) => format!("[{letter}] "),
        None => "    ".to_owned(),
    }
}

pub(super) fn decision_label(decision: Decision) -> &'static str {
    match decision {
        Decision::Move => "move",
        Decision::Reference => "reference",
        Decision::Drop => "drop",
    }
}
