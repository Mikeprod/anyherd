use super::*;

use anyherd_core::mention::{self};

use crate::log::Record;

#[tokio::test]
pub(super) async fn a_mention_of_a_moved_object_points_at_its_copy_and_that_copy_is_made_first() {
    let fake = Fake::default();
    let sources = [
        source_with_mentions("a", &[("b", "Beta")]),
        source("b", &[]),
    ];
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

    assert_eq!(fake.created(), ["b", "a"], "the mentioned copy comes first");
    assert_eq!(
        fake.body_of("new-2"),
        format!("See {}.", mention::markup(&id("new-1"), "Beta"))
    );
}

#[tokio::test]
pub(super) async fn a_mention_cycle_is_refused_before_any_create() {
    let fake = Fake::default();
    let sources = [
        source_with_mentions("a", &[("b", "Beta")]),
        source_with_mentions("b", &[("a", "Alpha")]),
    ];
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await;

    assert!(matches!(result, Err(ExecError::MentionCycle(_))));
    assert!(fake.created().is_empty());
}

#[tokio::test]
pub(super) async fn a_mention_kept_as_a_reference_is_written_as_text_and_is_logged() {
    let fake = Fake::default();
    let sources = [source_with_mentions("a", &[("b", "Beta")])];
    let mut plan = plan(&["a"], &[], &[]);
    plan.references = vec![id("b")];
    let mut journal = Vec::new();

    let report = run(&fake, &mut journal, &plan, &[id("a")], &sources, &[], 1)
        .await
        .unwrap();

    assert_eq!(fake.body_of("new-1"), "See Beta.");
    assert_eq!(report.links_dropped, 0);
    assert!(journal.contains(&Record::KeptLink {
        object: "new-1".into(),
        target_old: "b".into(),
    }));
}

#[tokio::test]
pub(super) async fn a_dropped_mention_stays_as_plain_text_and_is_logged() {
    let fake = Fake::default();
    let sources = [source_with_mentions("a", &[("b", "Beta")])];
    let mut plan = plan(&["a"], &[], &["b"]);
    plan.dropped = vec![id("b")];
    let mut journal = Vec::new();

    run(&fake, &mut journal, &plan, &[id("a")], &sources, &[], 1)
        .await
        .unwrap();

    assert_eq!(fake.body_of("new-1"), "See Beta.");
    assert!(journal.contains(&Record::Drop {
        object_old: "a".into(),
        object_new: "new-1".into(),
        target_old: "b".into(),
    }));
}

#[tokio::test]
pub(super) async fn a_mention_text_missing_from_the_markdown_is_refused_before_any_create() {
    let fake = Fake::default();
    let mut moved = source_with_mentions("a", &[("b", "Beta")]);
    moved.markdown = "nothing to place".into();
    let sources = [moved];
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &["b"]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await;

    assert!(matches!(result, Err(ExecError::MentionNotFound { .. })));
    assert!(fake.created().is_empty());
}

/// A target that is both a mention and a body link of the same copy keeps both: the
/// mention points at it and the body link block is written to it.
#[tokio::test]
pub(super) async fn a_mention_and_a_body_link_to_an_object_already_in_the_target_both_keep_it() {
    let fake = Fake::default();
    let mut linking = source_with_mentions("a", &[("b", "Beta")]);
    linking.blocks.push(link_block("b"));
    linking.body_links = vec![id("b")];
    let mut plan = plan(&["a"], &["b"], &[]);
    plan.already_in_target = vec![id("b")];
    let mut journal = Vec::new();

    run(&fake, &mut journal, &plan, &[id("a")], &[linking], &[], 1)
        .await
        .unwrap();

    let copy_a = copy_named(&journal, "a");
    assert_eq!(fake.body_links_of(&copy_a), vec![id("b")]);
    assert!(fake
        .body_of(&copy_a)
        .contains(&mention::markup(&id("b"), "Beta")));
}
