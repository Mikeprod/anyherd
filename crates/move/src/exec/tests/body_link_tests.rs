use super::*;

use crate::log::Record;

#[tokio::test]
pub(super) async fn a_dropped_body_link_keeps_its_text_in_the_copy() {
    let fake = Fake::default();
    let mut linking = source("a", &[]);
    linking.markdown = "<link object_id=\"b\">Old note</link>".into();
    linking.blocks = vec![link_block("b")];
    linking.body_links = vec![id("b")];
    let mut plan = plan(&["a"], &[], &["b"]);
    plan.dropped = vec![id("b")];
    let mut journal = Vec::new();

    run(&fake, &mut journal, &plan, &[id("a")], &[linking], &[], 1)
        .await
        .unwrap();

    let copy_a = copy_named(&journal, "a");
    assert_eq!(fake.body_of(&copy_a), "Old note");
    assert!(fake.body_links_of(&copy_a).is_empty());
}

#[tokio::test]
pub(super) async fn a_moved_body_link_leaves_no_text_in_the_copy() {
    let fake = Fake::default();
    let mut linking = source("a", &[]);
    linking.blocks = vec![link_block("b")];
    linking.body_links = vec![id("b")];
    let sources = [linking, source("b", &[])];
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await
    .unwrap();

    let copy_a = copy_named(&journal, "a");
    let body = fake.body_of(&copy_a);
    assert_eq!(body, "ANYHERD-BODY-LINK-0", "{body:?}");
    assert_eq!(fake.body_links_of(&copy_a).len(), 1);
}

#[tokio::test]
pub(super) async fn a_body_link_keeps_the_card_style_of_its_source_block() {
    let fake = Fake::default();
    let card = anyherd_core::body_link::LinkStyle {
        card_style: Some("card".into()),
        icon_size: Some("small".into()),
    };
    fake.state.lock().unwrap().link_styles.insert(
        id("a"),
        std::collections::BTreeMap::from([(id("b"), card.clone())]),
    );
    let mut linking = source("a", &[]);
    linking.blocks = vec![link_block("b")];
    linking.body_links = vec![id("b")];
    let sources = [linking, source("b", &[])];
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await
    .unwrap();

    assert_eq!(fake.state.lock().unwrap().placed_styles, vec![card]);
}

#[tokio::test]
pub(super) async fn a_body_link_to_a_moved_object_is_written_to_its_copy() {
    let fake = Fake::default();
    let mut linking = source("a", &[]);
    linking.blocks = vec![link_block("b")];
    linking.body_links = vec![id("b")];
    let sources = [linking, source("b", &[])];
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await
    .unwrap();

    let copy_a = copy_named(&journal, "a");
    let copy_b = copy_named(&journal, "b");
    assert_eq!(fake.body_links_of(&copy_a), vec![id(&copy_b)]);
    assert!(journal.contains(&Record::LinkRewrite {
        object_old: "a".into(),
        object_new: copy_a,
        target_old: "b".into(),
        target_new: copy_b,
    }));
}

#[tokio::test]
pub(super) async fn a_body_link_to_a_dropped_object_is_skipped_and_logged() {
    let fake = Fake::default();
    let mut linking = source("a", &[]);
    linking.blocks = vec![link_block("b")];
    linking.body_links = vec![id("b")];
    let mut plan = plan(&["a"], &[], &["b"]);
    plan.dropped = vec![id("b")];
    let mut journal = Vec::new();

    run(&fake, &mut journal, &plan, &[id("a")], &[linking], &[], 1)
        .await
        .unwrap();

    let copy_a = copy_named(&journal, "a");
    assert!(fake.body_links_of(&copy_a).is_empty());
    assert!(journal.contains(&Record::Drop {
        object_old: "a".into(),
        object_new: copy_a,
        target_old: "b".into(),
    }));
}

#[tokio::test]
pub(super) async fn a_body_link_to_an_object_already_in_the_target_keeps_its_id() {
    let fake = Fake::default();
    let mut linking = source("a", &[]);
    linking.blocks = vec![link_block("b")];
    linking.body_links = vec![id("b")];
    let mut plan = plan(&["a"], &[], &[]);
    plan.already_in_target = vec![id("b")];
    let mut journal = Vec::new();

    run(&fake, &mut journal, &plan, &[id("a")], &[linking], &[], 1)
        .await
        .unwrap();

    let copy_a = copy_named(&journal, "a");
    assert_eq!(fake.body_links_of(&copy_a), vec![id("b")]);
}

#[tokio::test]
pub(super) async fn a_body_link_kept_as_a_reference_is_written_as_text_to_the_source() {
    let fake = Fake::default();
    let mut linking = source("a", &[]);
    linking.markdown = "<link object_id=\"b\">Beta</link>".into();
    linking.blocks = vec![link_block("b")];
    linking.body_links = vec![id("b")];
    let mut plan = plan(&["a"], &[], &[]);
    plan.references = vec![id("b")];
    let mut journal = Vec::new();

    run(&fake, &mut journal, &plan, &[id("a")], &[linking], &[], 1)
        .await
        .unwrap();

    let copy_a = copy_named(&journal, "a");
    assert_eq!(
        fake.body_of(&copy_a),
        "[Beta](anytype://object?objectId=b&spaceId=src)"
    );
    assert!(fake.body_links_of(&copy_a).is_empty());
    assert!(journal.contains(&Record::KeptLink {
        object: copy_a.to_string(),
        target_old: "b".into(),
    }));
}
