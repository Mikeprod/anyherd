use super::*;

use anyherd_core::plan::Node;

use crate::exec::delete::deletion_order;

/// A source object, in the source space, as the fake's object list reads it.
fn seed_source(fake: &Fake, value: &str) {
    fake.seed(Node {
        id: id(value),
        space: SpaceId::new("src"),
        name: value.into(),
        type_key: "task".into(),
        refs: Vec::new(),
    });
}

/// `a` and `b`: both are moved, and both are in the source.
fn moved_pair() -> (Fake, [Copyable; 2]) {
    let fake = Fake::default();
    seed_source(&fake, "a");
    seed_source(&fake, "b");
    (fake, [source("a", &[]), source("b", &[])])
}

#[tokio::test]
pub(super) async fn the_moved_originals_are_archived_after_the_run() {
    let (fake, sources) = moved_pair();
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies, verifies and deletes");

    assert_eq!(report.deleted, [id("a"), id("b")]);
    assert_eq!(fake.deleted(), ["a", "b"]);
    assert!(journal.contains(&Record::Delete {
        id: "a".into(),
        permanent: false
    }));
    assert!(journal.contains(&Record::Delete {
        id: "b".into(),
        permanent: false
    }));
}

#[tokio::test]
pub(super) async fn without_the_flag_the_originals_stay() {
    let (fake, sources) = moved_pair();
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Keep,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies and verifies");

    assert!(report.deleted.is_empty());
    assert!(fake.deleted().is_empty(), "nothing is deleted");
    assert!(
        !journal
            .iter()
            .any(|record| matches!(record, Record::Delete { .. })),
        "no delete is logged"
    );
}

#[tokio::test]
pub(super) async fn an_original_an_outside_object_still_links_to_is_kept() {
    let (fake, sources) = moved_pair();
    seed_source(&fake, "k");
    // `k` stays in the source and links to `a` through its body.
    fake.state
        .lock()
        .unwrap()
        .links
        .insert(id("k"), vec![id("a")]);
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies, verifies and deletes what it can");

    assert_eq!(report.kept, [(id("a"), id("k"))]);
    assert_eq!(report.deleted, [id("b")]);
    assert_eq!(fake.deleted(), ["b"], "a stays, since k links to it");
}

#[tokio::test]
pub(super) async fn a_moved_object_does_not_keep_another_moved_object() {
    let (fake, sources) = moved_pair();
    // `b` is moved too and links to `a`: that link does not keep `a`.
    fake.state
        .lock()
        .unwrap()
        .links
        .insert(id("b"), vec![id("a")]);
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies, verifies and deletes");

    assert!(report.kept.is_empty());
    assert_eq!(fake.deleted(), ["a", "b"]);
}

#[tokio::test]
pub(super) async fn an_object_in_the_bin_that_links_to_an_original_keeps_it() {
    let (fake, sources) = moved_pair();
    seed_source(&fake, "k");
    // `k` is in the Bin and links to `a`: it is still an object outside the move.
    fake.state
        .lock()
        .unwrap()
        .links
        .insert(id("k"), vec![id("a")]);
    fake.archive("k");
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies, verifies and deletes what it can");

    assert_eq!(report.kept, [(id("a"), id("k"))]);
    assert_eq!(
        fake.deleted(),
        ["b"],
        "a stays, since the Bin object k links to it"
    );
}

#[tokio::test]
pub(super) async fn a_refused_archive_is_not_logged_as_done() {
    let (mut fake, sources) = moved_pair();
    fake.fail_delete_of = Some("a".into());
    let mut journal = Vec::new();

    let result = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await;

    assert!(result.is_err(), "the refused archive stops the step");
    assert!(
        !journal.contains(&Record::Delete {
            id: "a".into(),
            permanent: false
        }),
        "a record must not say a is gone when the call failed"
    );
    assert!(fake.deleted().is_empty());
}

#[test]
fn an_archive_made_before_a_crash_is_logged_and_not_repeated() {
    let fake = Fake::default();
    let sources = [source("a", &[]), source("b", &[])];
    let copies = BTreeMap::from([(id("a"), id("x")), (id("b"), id("y"))]);
    // The earlier run archived `a`, then stopped before writing its record.
    fake.archive("a");
    let mut journal = Vec::new();

    let deletion = block_on(delete_sources(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &sources,
        &[],
        &copies,
        SourceAction::Bin,
    ))
    .expect("the delete step runs");

    assert_eq!(deletion.deleted, [id("a"), id("b")]);
    assert_eq!(fake.deleted(), ["b"], "a is not archived a second time");
    assert!(journal.contains(&Record::Delete {
        id: "a".into(),
        permanent: false
    }));
}

#[test]
fn an_original_the_log_records_as_deleted_is_not_deleted_again() {
    let fake = Fake::default();
    let sources = [source("a", &[]), source("b", &[])];
    let copies = BTreeMap::from([(id("a"), id("x")), (id("b"), id("y"))]);
    let records = [Record::Delete {
        id: "a".into(),
        permanent: false,
    }];
    let mut journal = Vec::new();

    let deletion = block_on(delete_sources(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &sources,
        &records,
        &copies,
        SourceAction::Bin,
    ))
    .expect("the delete step runs");

    assert_eq!(deletion.deleted, [id("b")]);
    assert_eq!(fake.deleted(), ["b"]);
}

#[test]
fn collections_and_queries_come_before_their_items() {
    let mut collection = source("c", &[]);
    collection.type_key = "collection".into();
    let sources = [source("a", &[]), collection];

    let order = deletion_order(&plan(&["a", "c"], &[], &[]), &sources).expect("an order");

    assert_eq!(order, [id("c"), id("a")]);
}

/// Runs a future to completion on a fresh runtime, for the synchronous tests.
fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime")
        .block_on(future)
}

#[tokio::test]
pub(super) async fn an_original_a_bin_object_still_links_to_is_kept() {
    let (fake, sources) = moved_pair();
    // `bin` is archived in the source, and its link property points at `a`.
    seed_source(&fake, "bin");
    {
        let mut state = fake.state.lock().unwrap();
        state.bin.insert(id("bin"));
        state
            .refs
            .insert((id("bin"), "linked_projects".into()), vec![id("a")]);
    }
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies, verifies and deletes what it can");

    assert_eq!(report.kept, [(id("a"), id("bin"))]);
    assert_eq!(
        fake.deleted(),
        ["b"],
        "a stays, since an archived object links to it"
    );
}

#[tokio::test]
pub(super) async fn an_original_a_kept_collection_holds_is_kept() {
    let (fake, sources) = moved_pair();
    seed_source(&fake, "col");
    fake.state
        .lock()
        .unwrap()
        .collections
        .insert(id("col"), vec![id("a")]);
    // The collection is a kept object of type collection.
    fake.state
        .lock()
        .unwrap()
        .nodes
        .get_mut(&id("col"))
        .expect("seeded")
        .type_key = "collection".into();
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies, verifies and deletes what it can");

    assert_eq!(report.kept, [(id("a"), id("col"))]);
    assert_eq!(
        fake.deleted(),
        ["b"],
        "a stays, since a kept collection holds it"
    );
}

#[tokio::test]
pub(super) async fn a_permanent_delete_removes_the_original_and_logs_it_as_permanent() {
    let (fake, sources) = moved_pair();
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Permanent,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies, verifies and deletes");

    assert_eq!(report.deleted, [id("a"), id("b")]);
    assert_eq!(fake.deleted(), ["a", "b"]);
    assert!(!fake.state.lock().unwrap().bin.contains(&id("a")));
    assert!(journal.contains(&Record::Delete {
        id: "a".into(),
        permanent: true
    }));
}

#[tokio::test]
pub(super) async fn a_permanent_delete_also_removes_an_original_already_in_the_bin() {
    let (fake, sources) = moved_pair();
    fake.archive("a");
    let mut journal = Vec::new();

    let deletion = delete_sources(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &sources,
        &[],
        &BTreeMap::from([(id("a"), id("x")), (id("b"), id("y"))]),
        SourceAction::Permanent,
    )
    .await
    .expect("the delete step runs");

    assert_eq!(deletion.deleted, [id("a"), id("b")]);
    assert_eq!(
        fake.deleted(),
        ["a", "b"],
        "a is deleted for good, not skipped"
    );
    assert!(journal.contains(&Record::Delete {
        id: "a".into(),
        permanent: true
    }));
}

#[tokio::test]
pub(super) async fn keep_deletes_nothing() {
    let (fake, sources) = moved_pair();
    let mut journal = Vec::new();

    let report = run_and_delete(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        SourceAction::Keep,
        &mut |_: usize, _: usize| {},
    )
    .await
    .expect("the run copies and verifies");

    assert!(report.deleted.is_empty());
    assert!(fake.deleted().is_empty());
    assert!(!journal
        .iter()
        .any(|record| matches!(record, Record::Delete { .. })));
}
