//! Pure rendering: a function of `AppState` only (CLAUDE.md rule 4).

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::Line,
    widgets::{Block, Clear, Paragraph},
    Frame,
};

use crate::bulk::objects_word;
use crate::move_flow::MoveTarget;
use crate::state::AppState;
mod bin_view;
mod bulk_view;
mod copy_view;
mod help;
mod log_view;
mod panes;
mod preview;
mod review_view;
mod schema_view;
mod status;
#[cfg(test)]
mod tests;
mod util;

use bin_view::*;
use bulk_view::*;
use copy_view::*;
use help::*;
use log_view::*;
use panes::*;
pub use preview::preview_top_limit;
use preview::*;
use review_view::*;
use schema_view::*;
pub use status::clicked_path;
use status::*;
use util::*;

/// The panes and the status line of the main screen, laid out in `area`.
pub(crate) struct Areas {
    pub spaces: Rect,
    pub types: Rect,
    pub objects: Rect,
    pub preview: Rect,
    pub status: Rect,
}

pub(crate) fn areas(state: &AppState, area: Rect) -> Areas {
    let width = usize::from(area.width);
    let [main, status] = Layout::vertical([
        Constraint::Min(3),
        Constraint::Length(status_height(state, width)),
    ])
    .areas(area);
    let [left, objects, preview] = Layout::horizontal([
        Constraint::Percentage(20),
        Constraint::Percentage(40),
        Constraint::Percentage(40),
    ])
    .areas(main);
    let [spaces, types] =
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(left);
    Areas {
        spaces,
        types,
        objects,
        preview,
        status,
    }
}

/// The inside of the preview pane (within its border) on a screen of `screen`.
pub(crate) fn preview_inner(state: &AppState, screen: Rect) -> Rect {
    Block::bordered().inner(areas(state, screen).preview)
}

/// The object rows that fit on the screen in `state.screen`.
pub(crate) fn object_page_rows(state: &AppState) -> u16 {
    let inner = Block::bordered().inner(areas(state, state.screen).objects);
    split_filter_bar(inner)[1].height
}

pub fn render(frame: &mut Frame, state: &AppState) {
    let width = usize::from(frame.area().width);
    let Areas {
        spaces,
        types,
        objects,
        preview,
        status,
    } = areas(state, frame.area());

    render_spaces(frame, spaces, state);
    render_types(frame, types, state);
    render_objects(frame, objects, state);
    render_preview(frame, preview, state);
    frame.render_widget(Paragraph::new(status_lines(state, width)), status);

    if state.help_open {
        render_help(frame, frame.area());
    }
    if let Some(edit) = &state.bulk {
        render_bulk(frame, frame.area(), state, edit);
    }
    if let Some(action) = &state.bin {
        render_bin(frame, frame.area(), action);
    }
    if let Some(review) = &state.review {
        render_review(frame, frame.area(), state, review);
    }
    if let Some(screen) = &state.schema {
        render_schema(frame, frame.area(), state, screen);
    }
    if let Some(screen) = &state.copy {
        render_copy(frame, frame.area(), screen);
    }
    if let Some(screen) = &state.log {
        render_log(frame, frame.area(), state, screen);
    }
    if let Some(target) = &state.move_target {
        render_move_target(frame, frame.area(), state, target);
    } else if state.move_load.is_some() {
        render_move_loading(frame, frame.area());
    }
}

fn render_move_target(frame: &mut Frame, area: Rect, state: &AppState, target: &MoveTarget) {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines = vec![Line::from(format!(
        "move {} to:",
        objects_word(target.roots.len())
    ))];
    for (index, space) in target.spaces.iter().enumerate() {
        let marker = if index == target.cursor { ">" } else { " " };
        let read_only = if crate::access_flow::is_read_only(state, &space.id) {
            "  (read)"
        } else {
            ""
        };
        lines.push(Line::from(format!("{marker} {}{read_only}", space.name)));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("enter choose   j k move   esc cancel", dim));
    let height = (lines.len() as u16 + 2).min(area.height);
    let rect = centered(area, 50, height);
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" Move ")),
        rect,
    );
}

fn render_move_loading(frame: &mut Frame, area: Rect) {
    let rect = centered(area, 50, 3);
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(Line::raw("reading links for the move   esc cancels"))
            .block(Block::bordered().title(" Move ")),
        rect,
    );
}
