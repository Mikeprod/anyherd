use super::*;

use ratatui::{
    layout::Rect,
    text::Line,
    widgets::{Block, Clear, Paragraph},
    Frame,
};

pub(super) const HELP_LINES: &[&str] = &[
    "tab / shift-tab   move focus: spaces, objects, preview",
    "t                 focus the types pane",
    "j k / arrows      move; preview: scroll",
    "PgUp PgDn         objects, preview: a page at a time",
    "i                 preview: show or hide the ids and keys",
    "/                 filter bar (enter applies, esc cancels)",
    "F                 clear the filter",
    "space             Types: filter by type or Bin; Objects: select",
    "a / A             select all visible / clear selection",
    "e / g             set a property here / on the selection",
    "m                 move the selection or highlighted object to another space",
    "copy screen       m move, P move and delete, k copy only",
    "R / D             Bin: restore / delete for good",
    "r                 reload spaces (in the Bin, press twice)",
    "L                 open the move log",
    "p                 switch profile (prod asks for its name)",
    "?                 toggle this help",
    "ctrl+q            quit (main list only)",
];

/// The box is as wide as its longest line plus the two border columns, so no line is cut.
pub(super) fn help_width() -> u16 {
    let longest = HELP_LINES
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    u16::try_from(longest + 2).unwrap_or(u16::MAX)
}

pub(super) fn render_help(frame: &mut Frame, area: Rect) {
    let rect = centered(area, help_width(), HELP_LINES.len() as u16 + 2);
    frame.render_widget(Clear, rect);
    let lines: Vec<Line> = HELP_LINES.iter().map(|line| Line::from(*line)).collect();
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" Help ")),
        rect,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn every_help_line_is_shown_in_full() {
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).unwrap();
        terminal
            .draw(|frame| render_help(frame, frame.area()))
            .unwrap();
        let screen = terminal.backend().to_string();
        for line in HELP_LINES {
            assert!(screen.contains(line), "cut off: {line}\n{screen}");
        }
    }
}
