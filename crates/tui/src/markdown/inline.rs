use super::*;

use anyherd_core::body_link::{NOTE_END, NOTE_START};

use ratatui::{
    style::{Color, Modifier, Style},
    text::Span,
};

/// Inline formatting: `code`, **bold**, *italic* or _italic_, and [text](url).
/// Unmatched markers are kept as plain text.
pub fn inline(text: &str) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut i = 0;
    while i < chars.len() {
        if let Some(next) = escape_at(&chars, i) {
            plain.push(next);
            i += 2;
            continue;
        }
        if let Some(consumed) = note_at(&chars, i) {
            if !plain.is_empty() {
                spans.push(Span::raw(std::mem::take(&mut plain)));
            }
            let text: String = chars[i + 1..i + consumed - 1].iter().collect();
            spans.push(Span::styled(text, note_style()));
            i += consumed;
            continue;
        }
        match styled_token(&chars, i) {
            Some((consumed, parts)) => {
                if !plain.is_empty() {
                    spans.push(Span::raw(std::mem::take(&mut plain)));
                }
                spans.extend(parts);
                i += consumed;
            }
            None => {
                plain.push(chars[i]);
                i += 1;
            }
        }
    }
    if !plain.is_empty() {
        spans.push(Span::raw(plain));
    }
    spans
}

/// Recognises one formatted token starting at `i`. Returns how many characters
/// it used and the styled span.
pub(super) fn styled_token(chars: &[char], i: usize) -> Option<(usize, Vec<Span<'static>>)> {
    match chars[i] {
        '`' => {
            let end = find(chars, i + 1, "`")?;
            Some((end - i + 1, vec![span_of(&chars[i + 1..end], code_style())]))
        }
        '*' if starts_with(chars, i, "**") => {
            let end = find(chars, i + 2, "**")?;
            Some((end - i + 2, vec![span_of(&chars[i + 2..end], bold_style())]))
        }
        '*' | '_' => {
            let marker = chars[i].to_string();
            let end = find(chars, i + 1, &marker)?;
            if end == i + 1 {
                return None;
            }
            Some((
                end - i + 1,
                vec![span_of(&chars[i + 1..end], italic_style())],
            ))
        }
        '[' => {
            let close = find(chars, i + 1, "]")?;
            if chars.get(close + 1) != Some(&'(') {
                return None;
            }
            let paren = find(chars, close + 2, ")")?;
            Some((
                paren - i + 1,
                link_name_spans(&unescape(&chars[i + 1..close])),
            ))
        }
        _ => None,
    }
}

/// The spans of a link's name. A note inside the name (`gone`) is dimmed like the
/// other notes; the rest of the name is a link.
fn link_name_spans(name: &str) -> Vec<Span<'static>> {
    let link = Style::new()
        .fg(Color::Blue)
        .add_modifier(Modifier::UNDERLINED);
    let chars: Vec<char> = name.chars().collect();
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut index = 0;
    while index < chars.len() {
        if let Some(consumed) = note_at(&chars, index) {
            if !plain.is_empty() {
                spans.push(Span::styled(std::mem::take(&mut plain), link));
            }
            let note: String = chars[index + 1..index + consumed - 1].iter().collect();
            spans.push(Span::styled(note, note_style()));
            index += consumed;
            continue;
        }
        plain.push(chars[index]);
        index += 1;
    }
    if !plain.is_empty() {
        spans.push(Span::styled(plain, link));
    }
    spans
}

/// A note from `anyherd_core::body_link::tag` starting at `i`: how many characters it
/// uses, markers included, when the note is closed.
pub(super) fn note_at(chars: &[char], i: usize) -> Option<usize> {
    if chars.get(i) != Some(&NOTE_START) {
        return None;
    }
    let end = chars[i + 1..].iter().position(|&c| c == NOTE_END)?;
    Some(end + 2)
}

/// The character a backslash escapes at `i`, when `i` is a backslash before ASCII
/// punctuation (CommonMark). Anytype escapes `_` and `*` in names this way.
pub(super) fn escape_at(chars: &[char], i: usize) -> Option<char> {
    let next = *chars.get(i + 1)?;
    (chars[i] == '\\' && next.is_ascii_punctuation()).then_some(next)
}

/// `chars` with each escape replaced by the character it escapes.
fn unescape(chars: &[char]) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        match escape_at(chars, i) {
            Some(next) => {
                out.push(next);
                i += 2;
            }
            None => {
                out.push(chars[i]);
                i += 1;
            }
        }
    }
    out
}

pub(super) fn span_of(chars: &[char], style: Style) -> Span<'static> {
    Span::styled(chars.iter().collect::<String>(), style)
}

pub(super) fn starts_with(chars: &[char], at: usize, pattern: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    chars.len() >= at + pattern.len() && chars[at..at + pattern.len()] == pattern[..]
}

/// Index of the first `pattern` at or after `start`.
pub(super) fn find(chars: &[char], start: usize, pattern: &str) -> Option<usize> {
    let pattern: Vec<char> = pattern.chars().collect();
    if chars.len() < pattern.len() {
        return None;
    }
    (start..=chars.len() - pattern.len()).find(|&j| chars[j..j + pattern.len()] == pattern[..])
}
