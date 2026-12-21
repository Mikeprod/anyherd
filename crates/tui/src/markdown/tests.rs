use super::blocks::RULE_WIDTH;
use super::*;

use ratatui::{
    style::{Color, Modifier, Style},
    text::Line,
};

fn text(line: &Line) -> String {
    line.spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect()
}

#[test]
fn headings_lose_their_hashes_and_keep_their_text() {
    let lines = render("# Title\n## Section");
    assert_eq!(text(&lines[0]), "Title");
    assert_eq!(text(&lines[1]), "Section");
    // `Line::styled` puts the style on the line, which applies to every span.
    assert!(lines[0].style.add_modifier.contains(Modifier::BOLD));
}

#[test]
fn hash_without_space_is_not_a_heading() {
    let lines = render("#tag");
    assert_eq!(text(&lines[0]), "#tag");
}

#[test]
fn bullets_and_numbers_keep_their_markers() {
    let lines = render("- one\n  * nested\n1. first");
    assert_eq!(text(&lines[0]), "• one");
    assert_eq!(text(&lines[1]), "  • nested");
    assert_eq!(text(&lines[2]), "1. first");
}

#[test]
fn fenced_code_is_shown_verbatim_without_the_fences() {
    let lines = render("```rust\nlet x = **y**;\n```\nafter");
    assert_eq!(text(&lines[0]), "let x = **y**;");
    assert_eq!(lines[0].style.fg, Some(Color::Green));
    assert_eq!(text(&lines[1]), "after");
    assert_eq!(lines.len(), 2);
}

#[test]
fn rules_become_a_line() {
    let lines = render("---");
    assert_eq!(text(&lines[0]), "─".repeat(RULE_WIDTH));
}

#[test]
fn quotes_get_a_bar() {
    let lines = render("> quoted text");
    assert_eq!(text(&lines[0]), "│ quoted text");
}

#[test]
fn inline_bold_italic_and_code_are_styled() {
    let spans = inline("a **b** *c* `d` e");
    let styled: Vec<(String, Style)> = spans
        .iter()
        .map(|span| (span.content.to_string(), span.style))
        .collect();
    assert!(styled.contains(&("b".to_string(), bold_style())));
    assert!(styled.contains(&("c".to_string(), italic_style())));
    assert!(styled.contains(&("d".to_string(), code_style())));
    assert_eq!(styled.first().unwrap().0, "a ");
    assert_eq!(styled.last().unwrap().0, " e");
}

#[test]
fn links_show_their_text_only() {
    let spans = inline("see [the docs](https://example.com) now");
    let joined: String = spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(joined, "see the docs now");
}

#[test]
fn unmatched_markers_stay_as_text() {
    let spans = inline("2 * 3 and a_b and `open");
    let joined: String = spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(joined, "2 * 3 and a_b and `open");
}

#[test]
fn empty_input_gives_no_lines() {
    assert!(render("").is_empty());
}

#[test]
fn the_title_and_the_description_are_taken_out_of_the_body() {
    let source = "# move-live-a   \nlive move probe   \nProbe body   \n";
    assert_eq!(
        body_without_title_and_description(source, Some("live move probe")),
        "Probe body   "
    );
}

#[test]
fn a_body_without_a_description_keeps_its_other_lines() {
    let source = "# Name\n\nFirst paragraph.\n";
    assert_eq!(
        body_without_title_and_description(source, None),
        "First paragraph."
    );
}

#[test]
fn a_description_that_is_not_in_the_text_removes_nothing() {
    let source = "# Name\nBody line\n";
    assert_eq!(
        body_without_title_and_description(source, Some("Other")),
        "Body line"
    );
}

#[test]
fn a_link_name_with_escaped_underscores_shows_plain_and_underlined() {
    // Anytype writes a name with underscores as `spike\_linkcheck\_near`, and
    // the markdown read returns it that way (see docs/API-NOTES.md).
    let spans = inline(r"[spike\_linkcheck\_near](anytype://object?objectId=abc&spaceId=s.1)");
    assert_eq!(spans.len(), 1, "{spans:?}");
    assert_eq!(spans[0].content, "spike_linkcheck_near");
    assert_eq!(spans[0].style.fg, Some(Color::Blue));
    assert!(spans[0].style.add_modifier.contains(Modifier::UNDERLINED));
}

#[test]
fn escaped_markers_in_plain_text_are_literal() {
    let spans = inline(r"a \*b\* and \_c\_ end");
    let joined: String = spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(joined, "a *b* and _c_ end");
    assert!(spans.iter().all(|s| s.style != italic_style()));
}

#[test]
fn an_escaped_backslash_is_one_backslash() {
    let spans = inline(r"a\\b");
    let joined: String = spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(joined, r"a\b");
}

#[test]
fn a_backslash_before_a_letter_stays_as_it_is() {
    let spans = inline(r"C:\path");
    let joined: String = spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(joined, r"C:\path");
}

#[test]
fn a_link_line_from_the_markdown_read_shows_its_name() {
    let lines = render(r"[spike\_linkcheck\_near](anytype://object?objectId=abc&spaceId=s.1)    ");
    assert_eq!(text(&lines[0]).trim_end(), "spike_linkcheck_near");
}

#[test]
fn a_note_from_the_tag_is_dimmed_and_its_markers_are_not_shown() {
    let (s, e) = (
        anyterm_core::body_link::NOTE_START,
        anyterm_core::body_link::NOTE_END,
    );
    let source = format!("See [Task](anytype://object?objectId=a) {s} (mention){e} here.");
    let lines = render(&source);
    assert_eq!(text(&lines[0]), "See Task  (mention) here.");
    let note = lines[0]
        .spans
        .iter()
        .find(|span| span.content.contains("(mention)"))
        .expect("the note is its own span");
    assert_eq!(note.style.fg, Some(Color::DarkGray));
    assert!(note.style.add_modifier.contains(Modifier::ITALIC));
}

#[test]
fn a_link_whose_name_is_a_note_shows_the_note_dimmed_and_no_link_colour() {
    let (s, e) = (
        anyterm_core::body_link::NOTE_START,
        anyterm_core::body_link::NOTE_END,
    );
    let source = format!("[{s}(gone){e}](anytype://object?objectId=a) {s} (link block){e}");
    let lines = render(&source);
    assert_eq!(text(&lines[0]), "(gone)  (link block)");
    let gone = lines[0]
        .spans
        .iter()
        .find(|span| span.content.contains("(gone)"))
        .expect("the gone note is its own span");
    assert_eq!(gone.style.fg, Some(Color::DarkGray));
    assert!(!gone.style.add_modifier.contains(Modifier::UNDERLINED));
}

#[test]
fn a_mention_text_followed_by_a_note_keeps_the_text_as_a_link() {
    let (s, e) = (
        anyterm_core::body_link::NOTE_START,
        anyterm_core::body_link::NOTE_END,
    );
    let source = format!("[Task {s}(gone){e}](anytype://object?objectId=a)");
    let lines = render(&source);
    assert_eq!(text(&lines[0]), "Task (gone)");
    let task = lines[0]
        .spans
        .iter()
        .find(|span| span.content.contains("Task"))
        .expect("the text is a span");
    assert_eq!(task.style.fg, Some(Color::Blue));
}

#[test]
fn a_first_line_that_is_not_a_title_is_kept() {
    let source = "Body line\n# Later heading\n";
    assert_eq!(
        body_without_title_and_description(source, None),
        "Body line\n# Later heading"
    );
}
