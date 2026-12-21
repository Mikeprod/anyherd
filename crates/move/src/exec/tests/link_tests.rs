use super::*;

use anyterm_core::SpaceId;

use crate::log::Record;

use anyterm_core::plan::{Decision, Pending};

#[tokio::test]
pub(super) async fn a_link_between_moved_objects_points_at_their_copies() {
    let fake = Fake::default();
    let sources = [
        source("a", &[("linked_projects", &["b"])]),
        source("b", &[]),
    ];
    let mut journal = Vec::new();

    let report = run(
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

    assert_eq!(
        fake.refs_of("new-1", "linked_projects"),
        Some(vec![id("new-2")])
    );
    assert_eq!(report.links_rewritten, 1);
    assert!(journal.contains(&Record::LinkRewrite {
        object_old: "a".into(),
        object_new: "new-1".into(),
        target_old: "b".into(),
        target_new: "new-2".into(),
    }));
}

#[tokio::test]
pub(super) async fn a_link_to_an_object_already_in_the_target_is_kept_without_a_record() {
    let fake = Fake::default();
    let sources = [source("a", &[("linked_projects", &["c"])])];
    let mut journal = Vec::new();

    let report = run(
        &fake,
        &mut journal,
        &plan(&["a"], &["c"], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await
    .unwrap();

    assert_eq!(
        fake.refs_of("new-1", "linked_projects"),
        Some(vec![id("c")])
    );
    assert_eq!(report.links_rewritten, 0);
    assert_eq!(report.links_dropped, 0);
    assert!(!journal
        .iter()
        .any(|r| matches!(r, Record::LinkRewrite { .. } | Record::Drop { .. })));
}

#[tokio::test]
pub(super) async fn a_dropped_link_is_removed_and_logged() {
    let fake = Fake::default();
    let sources = [source("a", &[("linked_projects", &["x"])])];
    let mut journal = Vec::new();

    let report = run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &["x"]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await
    .unwrap();

    assert_eq!(fake.refs_of("new-1", "linked_projects"), Some(vec![]));
    assert_eq!(report.links_dropped, 1);
    assert!(journal.contains(&Record::Drop {
        object_old: "a".into(),
        object_new: "new-1".into(),
        target_old: "x".into(),
    }));
}

#[tokio::test]
pub(super) async fn a_copy_that_would_keep_a_source_object_is_refused_before_any_create() {
    let fake = Fake::default();
    let sources = [source("a", &[("linked_projects", &["x"])])];
    let mut plan = plan(&["a"], &[], &[]);
    plan.references = vec![id("x")];
    let mut journal = Vec::new();

    let result = run(&fake, &mut journal, &plan, &[id("a")], &sources, &[], 1).await;

    assert!(matches!(result, Err(ExecError::KeptLink { .. })));
    assert!(fake.created().is_empty());
    assert!(journal.is_empty());
}

#[tokio::test]
pub(super) async fn an_undecided_dependency_refuses_the_run() {
    let fake = Fake::default();
    let mut plan = plan(&["a"], &[], &[]);
    plan.pending = vec![Pending {
        id: id("x"),
        space: SpaceId::new("src"),
        name: "x".into(),
        type_key: "task".into(),
        referenced_by: id("a"),
        in_source: true,
        suggested: Some(Decision::Move),
        via: Vec::new(),
        reference_allowed: false,
    }];
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan,
        &[id("a")],
        &[source("a", &[])],
        &[],
        1,
    )
    .await;

    assert!(matches!(result, Err(ExecError::Undecided(1))));
    assert!(fake.created().is_empty());
}

#[tokio::test]
pub(super) async fn a_collection_holding_a_moved_collection_is_refused_before_any_create() {
    let fake = Fake::default();
    let mut outer = source("c", &[]);
    outer.type_key = "collection".into();
    outer.members = vec![id("d")];
    let mut inner = source("d", &[]);
    inner.type_key = "collection".into();
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["c", "d"], &[], &[]),
        &[id("c"), id("d")],
        &[outer, inner],
        &[],
        1,
    )
    .await;

    match result {
        Err(ExecError::NestedCollection { outer, inner }) => {
            assert_eq!(outer, "c");
            assert_eq!(inner, "d");
        }
        other => panic!("expected NestedCollection, got {other:?}"),
    }
    assert!(fake.created().is_empty());
}

#[tokio::test]
pub(super) async fn a_nested_collection_is_named_even_when_other_objects_are_unread() {
    let fake = Fake::default();
    let mut outer = source("c", &[]);
    outer.type_key = "collection".into();
    outer.members = vec![id("d")];
    let mut inner = source("d", &[]);
    inner.type_key = "collection".into();
    let mut plan = plan(&["c", "d"], &[], &[]);
    plan.needs_fetch = vec![id("m1"), id("m2")];
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan,
        &[id("c"), id("d")],
        &[outer, inner],
        &[],
        1,
    )
    .await;

    assert!(matches!(result, Err(ExecError::NestedCollection { .. })));
    assert!(fake.created().is_empty());
}

#[test]
pub(super) fn a_plan_that_needs_reads_names_the_objects_it_could_not_read() {
    let error = ExecError::NeedsFetch(vec![id("m1"), id("m2")]);

    let text = error.to_string();

    assert!(text.contains("could not read 2 objects"), "{text}");
    assert!(text.contains("m1, m2"), "{text}");
    assert!(text.contains("Nothing was written"), "{text}");
}
