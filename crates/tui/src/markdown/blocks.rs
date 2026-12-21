use super::*;
use anyterm_core::body_link::is_rule;

use ratatui::{
    style::{Color, Style},
    text::{Line, Span},
};

pub(super) const RULE_WIDTH: usize = 40;

/// Renders a whole Markdown document, one `Line` per source line.
pub fn render(source: &str) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let mut in_code = false;
    for raw in source.lines() {
        let trimmed = raw.trim_start();
        if trimmed.starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            lines.push(Line::styled(raw.to_owned(), code_style()));
        } else {
            lines.push(block_line(raw));
        }
    }
    lines
}

/// The body of a preview: the Markdown without its title line (the object's
/// name, which the preview shows above the body) and without the description
/// line, which the preview shows on its own. Leading blank lines are dropped.
pub fn body_without_title_and_description(source: &str, description: Option<&str>) -> String {
    let mut lines: Vec<&str> = source.lines().collect();
    if lines
        .first()
        .and_then(|line| heading(line.trim_start()))
        .is_some_and(|(level, _)| level == 1)
    {
        lines.remove(0);
    }
    if let Some(description) = description.map(str::trim).filter(|text| !text.is_empty()) {
        if let Some(index) = lines.iter().position(|line| line.trim() == description) {
            lines.remove(index);
        }
    }
    let first = lines.iter().position(|line| !line.trim().is_empty());
    first.map_or_else(String::new, |first| lines[first..].join("\n"))
}

pub(super) fn block_line(raw: &str) -> Line<'static> {
    let trimmed = raw.trim_start();
    let indent = " ".repeat(raw.len() - trimmed.len());

    if trimmed.is_empty() {
        return Line::from("");
    }
    if is_rule(trimmed) {
        return Line::styled("─".repeat(RULE_WIDTH), Style::new().fg(Color::DarkGray));
    }
    if let Some((level, text)) = heading(trimmed) {
        return Line::styled(text.to_owned(), heading_style(level));
    }
    if let Some(quote) = trimmed.strip_prefix('>') {
        let mut spans = vec![Span::styled("│ ", quote_style())];
        spans.extend(inline(quote.trim_start()).into_iter().map(|span| {
            let style = span.style.patch(quote_style());
            Span::styled(span.content.into_owned(), style)
        }));
        return Line::from(spans);
    }
    if let Some(item) = bullet(trimmed) {
        let mut spans = vec![Span::raw(format!("{indent}• "))];
        spans.extend(inline(item));
        return Line::from(spans);
    }
    if let Some((number, item)) = numbered(trimmed) {
        let mut spans = vec![Span::raw(format!("{indent}{number}. "))];
        spans.extend(inline(item));
        return Line::from(spans);
    }
    Line::from(inline(trimmed))
}

/// `# Title` to `###### Title`, returning the level and the text.
pub(super) fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &line[level..];
    rest.strip_prefix(' ').map(|text| (level, text.trim()))
}

pub(super) fn bullet(line: &str) -> Option<&str> {
    ["- ", "* ", "+ "]
        .iter()
        .find_map(|marker| line.strip_prefix(marker))
}

/// `1. item` returning the number and the item text.
pub(super) fn numbered(line: &str) -> Option<(&str, &str)> {
    let digits = line.chars().take_while(char::is_ascii_digit).count();
    if digits == 0 {
        return None;
    }
    let rest = &line[digits..];
    rest.strip_prefix(". ").map(|item| (&line[..digits], item))
}
