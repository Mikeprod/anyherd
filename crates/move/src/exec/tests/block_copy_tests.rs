use super::*;

use anyherd_core::mention;

fn text_block(kind: &str, text: &str) -> serde_json::Value {
    serde_json::json!({ "type": kind, "text": text })
}

fn copies_of(pairs: &[(&str, &str)]) -> BTreeMap<ObjectId, ObjectId> {
    pairs.iter().map(|(old, new)| (id(old), id(new))).collect()
}

#[test]
fn a_block_keeps_its_kind_and_its_other_fields() {
    let mut linking = source("a", &[]);
    linking.blocks = vec![
        text_block("heading_1", "Title"),
        text_block("bulleted_list_item", "item"),
        serde_json::json!({ "type": "code", "text": "x = 1", "language": "rust" }),
        serde_json::json!({ "type": "divider" }),
    ];

    let blocks = copy_blocks(&plan(&["a"], &[], &[]), &linking, &BTreeMap::new()).unwrap();

    assert_eq!(blocks, linking.blocks);
}

#[test]
fn a_link_to_a_moved_or_kept_object_becomes_its_placeholder_paragraph() {
    let mut linking = source("a", &[]);
    linking.blocks = vec![
        text_block("paragraph", "Before"),
        serde_json::json!({ "type": "link", "object_id": "b" }),
        serde_json::json!({ "type": "link", "object_id": "k" }),
    ];
    linking.body_links = vec![id("b"), id("k")];
    let mut plan = plan(&["a", "b"], &["k"], &[]);
    plan.already_in_target = vec![id("k")];

    let blocks = copy_blocks(&plan, &linking, &copies_of(&[("b", "new-b")])).unwrap();

    assert_eq!(
        blocks,
        vec![
            text_block("paragraph", "Before"),
            text_block("paragraph", "ANYHERD-BODY-LINK-0"),
            text_block("paragraph", "ANYHERD-BODY-LINK-1"),
        ]
    );
}

#[test]
fn a_dropped_link_keeps_its_text_as_a_paragraph_and_one_with_no_text_is_left_out() {
    let mut linking = source("a", &[]);
    linking.markdown = "<link object_id=\"b\">Old note</link>".into();
    linking.blocks = vec![
        serde_json::json!({ "type": "link", "object_id": "b" }),
        serde_json::json!({ "type": "link", "object_id": "c" }),
    ];
    linking.body_links = vec![id("b"), id("c")];
    let mut plan = plan(&["a"], &[], &["b", "c"]);
    plan.dropped = vec![id("b"), id("c")];

    let blocks = copy_blocks(&plan, &linking, &BTreeMap::new()).unwrap();

    assert_eq!(blocks, vec![text_block("paragraph", "Old note")]);
}

#[test]
fn a_link_kept_as_a_reference_becomes_a_markdown_link_to_the_source() {
    let mut linking = source("a", &[]);
    linking.markdown = "<link object_id=\"b\">Beta</link>".into();
    linking.blocks = vec![serde_json::json!({ "type": "link", "object_id": "b" })];
    linking.body_links = vec![id("b")];
    let mut plan = plan(&["a"], &[], &[]);
    plan.references = vec![id("b")];

    let blocks = copy_blocks(&plan, &linking, &BTreeMap::new()).unwrap();

    assert_eq!(
        blocks,
        vec![text_block(
            "paragraph",
            "[Beta](anytype://object?objectId=b&spaceId=src)"
        )]
    );
}

#[test]
fn a_mention_in_a_block_points_at_the_copy_of_a_moved_object() {
    let mut linking = source("a", &[]);
    linking.blocks = vec![text_block(
        "heading_2",
        &format!(
            "See {} and {}",
            mention::markup(&id("b"), "Beta"),
            mention::markup(&id("d"), "Delta")
        ),
    )];
    linking.mentions = vec![
        Mention {
            object: id("b"),
            text: "Beta".into(),
        },
        Mention {
            object: id("d"),
            text: "Delta".into(),
        },
    ];
    let mut plan = plan(&["a", "b"], &[], &["d"]);
    plan.dropped = vec![id("d")];

    let blocks = copy_blocks(&plan, &linking, &copies_of(&[("b", "new-b")])).unwrap();

    assert_eq!(
        blocks,
        vec![text_block(
            "heading_2",
            &format!("See {} and Delta", mention::markup(&id("new-b"), "Beta")),
        )]
    );
}
