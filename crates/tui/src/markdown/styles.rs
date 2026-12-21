use ratatui::style::{Color, Modifier, Style};

pub(super) fn heading_style(level: usize) -> Style {
    let style = Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD);
    if level == 1 {
        style.add_modifier(Modifier::UNDERLINED)
    } else {
        style
    }
}

pub(super) fn code_style() -> Style {
    Style::new().fg(Color::Green)
}

pub(super) fn quote_style() -> Style {
    Style::new().fg(Color::Gray).add_modifier(Modifier::ITALIC)
}

pub(super) fn bold_style() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

pub(super) fn italic_style() -> Style {
    Style::new().add_modifier(Modifier::ITALIC)
}

/// A note the preview adds after a link (a mention or a link block). It is not part
/// of the text, so it is dimmed.
pub(super) fn note_style() -> Style {
    Style::new()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::ITALIC)
}
