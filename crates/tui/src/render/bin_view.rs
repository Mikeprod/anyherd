use super::*;

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Clear, Paragraph, Wrap},
    Frame,
};

use crate::bin_flow::{preview_lines, BinAction, BinOp};

/// The restore or delete preview: names, the typed count and any refusal.
pub(super) fn render_bin(frame: &mut Frame, area: Rect, action: &BinAction) {
    let lines: Vec<Line<'static>> = preview_lines(action)
        .into_iter()
        .enumerate()
        .map(|(index, text)| {
            if index == 0 {
                Line::styled(text, Style::new().add_modifier(Modifier::BOLD))
            } else if text.starts_with("esc") {
                Line::styled(text, Style::new().fg(Color::DarkGray))
            } else {
                Line::from(text)
            }
        })
        .collect();
    let height = (lines.len() as u16 + 2).min(area.height);
    let rect = centered(area, 72, height);
    let title = match action.op {
        BinOp::Restore => " Restore from the Bin ",
        BinOp::PermanentDelete => " Delete from the Bin ",
    };
    frame.render_widget(Clear, rect);
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(title)),
        rect,
    );
}
