use super::*;

fn id(value: &str) -> ObjectId {
    ObjectId::new(value)
}

fn link_to(text: &str, object: &str) -> String {
    format!("[{text}](anytype://object?objectId={object}\\&spaceId=s.1)")
}

#[test]
fn gone_links_shows_a_gone_link_block_as_the_gone_note_and_keeps_its_link() {
    let body = format!(
        "Text {} and {}.",
        link_to("Old name", "g"),
        link_to("B", "k")
    );
    let out = gone_links(&body, &[id("g")]);
    let (s, e) = (NOTE_START, NOTE_END);
    let expected = format!(
        "Text [{s}(gone){e}](anytype://object?objectId=g\\&spaceId=s.1) and {}.",
        link_to("B", "k"),
    );
    assert_eq!(out, expected);
}

#[test]
fn gone_links_leaves_a_body_without_gone_links_as_it_is() {
    let body = format!("Text {}.", link_to("B", "k"));
    assert_eq!(gone_links(&body, &[id("g")]), body);
}

#[test]
fn tag_notes_each_link_as_a_mention_a_link_block_or_both() {
    let body = format!(
        "{} and {} and {} and {}.",
        link_to("A", "m"),
        link_to("B", "k"),
        link_to("C", "both"),
        link_to("D", "none"),
    );
    let out = tag(&body, &[id("m"), id("both")], &[id("k"), id("both")], &[]);
    let (s, e) = (NOTE_START, NOTE_END);
    let expected = format!(
        "{}{s} (mention){e} and {}{s} (link block){e} and {}{s} (mention, link block){e} and {}.",
        link_to("A", "m"),
        link_to("B", "k"),
        link_to("C", "both"),
        link_to("D", "none"),
    );
    assert_eq!(out, expected);
}

#[test]
fn tag_adds_in_bin_to_the_note_of_an_archived_mention_or_link_block() {
    let body = format!("{} and {}.", link_to("A", "m"), link_to("B", "k"));
    let out = tag(&body, &[id("m")], &[id("k")], &[id("m"), id("k")]);
    let (s, e) = (NOTE_START, NOTE_END);
    let expected = format!(
        "{}{s} (mention, in Bin){e} and {}{s} (link block, in Bin){e}.",
        link_to("A", "m"),
        link_to("B", "k"),
    );
    assert_eq!(out, expected);
}

#[test]
fn tag_gives_no_note_to_an_archived_link_that_is_neither_mention_nor_block() {
    let body = link_to("A", "m");
    assert_eq!(tag(&body, &[], &[], &[id("m")]), body);
}

#[test]
fn mention_in_bin_note_names_the_kind_and_the_bin() {
    assert_eq!(
        mention_in_bin_note(),
        format!("{NOTE_START} (mention, in Bin){NOTE_END}")
    );
}

#[test]
fn refer_writes_a_kept_link_as_markdown_and_leaves_the_others_marked() {
    let body = "See <link object_id=\"b\">Beta</link> and <link object_id=\"c\">Gamma</link>.";
    let out = refer(body, &[id("b")], "src");
    assert_eq!(
        out,
        "See [Beta](anytype://object?objectId=b&spaceId=src) and <link object_id=\"c\">Gamma</link>."
    );
}

fn text(text: &str) -> Block {
    Block::Text(text.to_owned())
}

#[test]
fn place_unseen_puts_a_link_after_the_text_block_before_it() {
    let body = "## Details\n\nMention of an object in the other space: *C*\n\nEnd.";
    let blocks = [
        text("Details"),
        Block::Link(id("b")),
        text("Mention of an object in the other space: <mention object_id=\"c\">C</mention>"),
        Block::Link(id("d")),
        text("End."),
    ];
    let links = [
        (id("b"), "B (in Target scratch)".to_owned()),
        (id("d"), "D (in Target scratch)".to_owned()),
    ];
    assert_eq!(
        place_unseen(body, &blocks, &links),
        "## Details\n\n[B (in Target scratch)](anytype://object?objectId=b)\n\n\
         Mention of an object in the other space: *C*\n\n\
         [D (in Target scratch)](anytype://object?objectId=d)\n\n\
         End."
    );
}

#[test]
fn place_unseen_puts_a_link_before_any_text_first() {
    let body = "Text.";
    let blocks = [Block::Link(id("b")), text("Text.")];
    let links = [(id("b"), "B".to_owned())];
    assert_eq!(
        place_unseen(body, &blocks, &links),
        "[B](anytype://object?objectId=b)\n\nText."
    );
}

#[test]
fn place_unseen_puts_a_link_after_a_divider_not_before_it() {
    let body = "## Details\n\n---\n\nEnd.";
    let blocks = [
        text("Details"),
        Block::Rule,
        Block::Link(id("b")),
        text("End."),
    ];
    let links = [(id("b"), "B".to_owned())];
    assert_eq!(
        place_unseen(body, &blocks, &links),
        "## Details\n\n---\n\n[B](anytype://object?objectId=b)\n\nEnd."
    );
}

#[test]
fn place_unseen_puts_a_link_before_a_leading_divider_after_it() {
    let body = "---\n\nText.";
    let blocks = [Block::Rule, Block::Link(id("b")), text("Text.")];
    let links = [(id("b"), "B".to_owned())];
    assert_eq!(
        place_unseen(body, &blocks, &links),
        "---\n\n[B](anytype://object?objectId=b)\n\nText."
    );
}

#[test]
fn is_rule_matches_three_or_more_of_one_rule_character() {
    assert!(is_rule(" --- "));
    assert!(is_rule("* * *"));
    assert!(is_rule("___"));
    assert!(!is_rule("--"));
    assert!(!is_rule("-*-"));
    assert!(!is_rule("text ---"));
}

#[test]
fn place_unseen_appends_a_link_the_blocks_do_not_name() {
    let body = "Text.";
    let links = [(id("b"), "B".to_owned())];
    assert_eq!(
        place_unseen(body, &[], &links),
        "Text.\n\n[B](anytype://object?objectId=b)"
    );
}

#[test]
fn place_unseen_keeps_a_link_the_markdown_already_names() {
    let body = format!("See {}", link_to("A", "a"));
    let blocks = [text("See A"), Block::Link(id("a"))];
    assert_eq!(place_unseen(&body, &blocks, &[(id("a"), "A".into())]), body);
}

#[test]
fn place_unseen_with_no_missing_links_keeps_the_body() {
    assert_eq!(place_unseen("Text.   ", &[], &[]), "Text.   ");
}

#[test]
fn link_style_is_empty_by_default() {
    assert_eq!(LinkStyle::default().card_style, None);
    assert_eq!(LinkStyle::default().icon_size, None);
}

#[test]
fn mark_turns_a_block_link_into_markup_even_across_lines() {
    let body = format!("Intro\n{}\nEnd", link_to("TEST Spec\nFirst line", "a"));
    assert_eq!(
        mark(&body, &[id("a")]),
        "Intro\n<link object_id=\"a\">TEST Spec\nFirst line</link>\nEnd"
    );
}

#[test]
fn mark_keeps_links_to_other_objects() {
    let body = format!("{}\n{}", link_to("A", "a"), link_to("B", "b"));
    assert_eq!(
        mark(&body, &[id("a")]),
        format!("<link object_id=\"a\">A</link>\n{}", link_to("B", "b"))
    );
}

#[test]
fn mark_does_not_match_an_id_that_only_starts_the_same() {
    let body = link_to("Long", "abc");
    assert_eq!(mark(&body, &[id("ab")]), body);
}

#[test]
fn mark_leaves_text_without_links_alone() {
    assert_eq!(mark("Plain text.", &[id("a")]), "Plain text.");
}

#[test]
fn place_puts_the_token_where_a_placed_link_was() {
    let body = "Intro\n<link object_id=\"a\">Spec</link>\nEnd";
    assert_eq!(
        place(body, &[(id("a"), Some("TOKEN-0".into()))]),
        "Intro\n\n\nTOKEN-0\n\n\nEnd"
    );
}

#[test]
fn place_keeps_the_text_of_a_dropped_link_with_its_line_breaks() {
    let body = "Intro\n<link object_id=\"b\">Old\nnote</link>\nEnd";
    assert_eq!(place(body, &[(id("b"), None)]), "Intro\nOld\nnote\nEnd");
}

#[test]
fn place_keeps_the_text_of_a_link_it_was_not_told_about() {
    let body = "See <link object_id=\"c\">Other</link>.";
    assert_eq!(place(body, &[]), "See Other.");
}

#[test]
fn place_leaves_unmarked_text_alone() {
    assert_eq!(
        place("Plain [text](x) here.", &[(id("b"), None)]),
        "Plain [text](x) here."
    );
}

#[test]
fn label_of_finds_the_text_of_the_marked_link_to_an_object() {
    let body =
        "Intro\n<link object_id=\"a\">Alpha\nline</link>\n<link object_id=\"ab\">Other</link>";
    assert_eq!(label_of(body, &id("a")), Some("Alpha\nline".into()));
    assert_eq!(label_of(body, &id("ab")), Some("Other".into()));
    assert_eq!(label_of(body, &id("missing")), None);
}

#[test]
fn place_keeps_a_malformed_markup_as_it_is() {
    let body = "A <link object_id=\"a\">never closed";
    assert_eq!(place(body, &[]), body);
}

#[test]
fn comparable_leaves_out_object_links_placeholders_and_blank_lines() {
    let body = "# Root 
See
[Spec](anytype://object?objectId=x&spaceId=s.1)

ANYHERD-BODY-LINK-0
.   ";
    assert_eq!(
        comparable(body),
        "# Root
See
."
    );
}

#[test]
fn comparable_keeps_the_text_of_a_dropped_link() {
    assert_eq!(comparable("See Old note."), "See Old note.");
}

#[test]
fn comparable_removes_a_link_whose_text_spans_lines() {
    let body = "Intro
[Bin link
Only a body link.](anytype://object?objectId=b&spaceId=s.1)
End";
    assert_eq!(
        comparable(body),
        "Intro
End"
    );
}

#[test]
fn a_marked_body_resolves_from_the_markdown_export_as_read() {
    // Read from `format=md` on a live root with two body links and two mentions.
    let body = "# Root   \nRoot. Mentions [Groceries](anytype://object?objectId=g1&spaceId=s.1) (live) and [Old](anytype://object?objectId=m1&spaceId=s.1) (Bin).   \n[Spec](anytype://object?objectId=sp1&spaceId=s.1)    \n[Bin link\nOnly a body link.](anytype://object?objectId=bin1&spaceId=s.1)    \n";
    let marked = mark(body, &[id("sp1"), id("bin1")]);
    let resolved = place(
        &marked,
        &[(id("sp1"), Some("TOKEN-0".into())), (id("bin1"), None)],
    );
    assert!(!resolved.contains("sp1"), "{resolved:?}");
    assert!(!resolved.contains("bin1"), "{resolved:?}");
    assert!(resolved.contains("TOKEN-0"), "{resolved:?}");
    assert!(
        resolved.contains("Bin link\nOnly a body link."),
        "{resolved:?}"
    );
    assert!(
        resolved.contains("g1") && resolved.contains("m1"),
        "{resolved:?}"
    );
}
