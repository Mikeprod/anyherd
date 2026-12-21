//! A short label for an object that has no name, taken from the start of its body.
//! Notes have no name in the API (`docs/API-NOTES.md`, "Note objects have no name
//! in search"), so the first line of the text stands in for it.

/// How many characters a label may have before it is cut.
pub const LABEL_CHARS: usize = 40;

/// The label for a body: its first non-empty line, as plain text, cut to at most
/// `max_chars` characters (the last one is `…`). `None` when the body has no text.
pub fn label(markdown: &str, max_chars: usize) -> Option<String> {
    let line = markdown
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())?;
    let text = plain(strip_marker(line));
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return None;
    }
    if text.chars().count() <= max_chars {
        return Some(text);
    }
    let kept: String = text.chars().take(max_chars.saturating_sub(1)).collect();
    Some(format!("{kept}…"))
}

/// Drops a heading, quote or list marker at the start of the line.
fn strip_marker(line: &str) -> &str {
    let without_heading = line.trim_start_matches('#').trim_start();
    for marker in ["> ", "- ", "* ", "+ "] {
        if let Some(rest) = without_heading.strip_prefix(marker) {
            return rest.trim_start();
        }
    }
    without_heading
}

/// The text of the markdown: a link `[text](target)` keeps its text, and emphasis
/// and code marks are removed.
fn plain(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '[' {
            if let Some((text, end)) = link_at(&chars, i) {
                out.push_str(&text);
                i = end;
                continue;
            }
        }
        if !matches!(chars[i], '*' | '`') {
            out.push(chars[i]);
        }
        i += 1;
    }
    out
}

/// A link starting at `start`: its text and the index after its `)`.
fn link_at(chars: &[char], start: usize) -> Option<(String, usize)> {
    let close_text = (start + 1..chars.len()).find(|&i| chars[i] == ']')?;
    if chars.get(close_text + 1) != Some(&'(') {
        return None;
    }
    let close_target = (close_text + 2..chars.len()).find(|&i| chars[i] == ')')?;
    let text: String = chars[start + 1..close_text].iter().collect();
    Some((text, close_target + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heading_gives_its_text_without_the_marker_or_trailing_spaces() {
        assert_eq!(
            label("# TEST Live: Spec   \nA live spec.   \n", 40),
            Some("TEST Live: Spec".into())
        );
    }

    #[test]
    fn a_note_gives_its_first_line() {
        assert_eq!(
            label("Milk, eggs, bread.   \nMore.\n", 40),
            Some("Milk, eggs, bread.".into())
        );
    }

    #[test]
    fn leading_blank_lines_and_list_markers_are_skipped() {
        assert_eq!(
            label("\n\n- read `API-NOTES.md`\n", 40),
            Some("read API-NOTES.md".into())
        );
    }

    #[test]
    fn a_link_keeps_its_text_and_drops_its_target() {
        assert_eq!(
            label("See [Target one](anytype://object?objectId=x) now", 40),
            Some("See Target one now".into())
        );
    }

    #[test]
    fn a_long_line_is_cut_with_an_ellipsis_to_the_limit() {
        let text = "a".repeat(60);
        let got = label(&text, 40).unwrap();
        assert_eq!(got.chars().count(), 40);
        assert!(got.ends_with('…'));
    }

    #[test]
    fn a_body_without_text_has_no_label() {
        assert_eq!(label("   \n\n", 40), None);
        assert_eq!(label("", 40), None);
    }
}
