use super::*;

use crate::log::Record;

#[tokio::test]
pub(super) async fn copies_are_logged_in_plan_order_with_intent_before_each_create() {
    let fake = Fake::default();
    let sources = [source("a", &[]), source("b", &[])];
    let mut journal = Vec::new();

    let report = run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        7,
    )
    .await
    .unwrap();

    assert_eq!(fake.created(), ["a", "b"]);
    assert_eq!(report.copied, 2);
    assert_eq!(
        without_times(journal),
        vec![
            Record::Plan {
                started: 7,
                source: "src".into(),
                target: "dst".into(),
                roots: vec!["a".into()],
                to_move: vec!["a".into(), "b".into()],
            },
            intent_record("a"),
            copy_record("a", "new-1"),
            intent_record("b"),
            copy_record("b", "new-2"),
            Record::Verify {
                passed: true,
                detail: "2 copies".into(),
            },
        ]
    );
}

#[tokio::test]
pub(super) async fn progress_is_reported_once_per_object_in_plan_order() {
    let fake = Fake::default();
    let sources = [source("a", &[]), source("b", &[]), source("c", &[])];
    let mut journal = Vec::new();
    let mut seen = Vec::new();

    run_with_progress(
        &fake,
        &mut journal,
        &plan(&["a", "b", "c"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        &[],
        1,
        &mut |done: usize, total: usize| seen.push((done, total)),
    )
    .await
    .unwrap();

    assert_eq!(seen, [(1, 3), (2, 3), (3, 3)]);
    assert_eq!(fake.created(), ["a", "b", "c"]);
}

#[tokio::test]
pub(super) async fn a_resumed_run_counts_the_copies_the_log_already_has() {
    let fake = Fake::default();
    fake.seed_in_target("old-a", "a", "", BTreeMap::new());
    let records = vec![intent_record("a"), copy_record("a", "old-a")];
    let sources = [source("a", &[]), source("b", &[])];
    let mut journal = Vec::new();
    let mut seen = Vec::new();

    run_with_progress(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &records,
        &[],
        1,
        &mut |done: usize, total: usize| seen.push((done, total)),
    )
    .await
    .unwrap();

    assert_eq!(seen, [(2, 2)]);
}

#[tokio::test]
pub(super) async fn a_resumed_run_skips_copies_the_log_already_names() {
    let fake = Fake::default();
    fake.seed_in_target("old-copy", "a", "", BTreeMap::new());
    let records = vec![
        Record::Plan {
            started: 1,
            source: "src".into(),
            target: "dst".into(),
            roots: vec!["a".into()],
            to_move: vec!["a".into(), "b".into()],
        },
        intent_record("a"),
        copy_record("a", "old-copy"),
    ];
    let sources = [source("a", &[]), source("b", &[])];
    let mut journal = Vec::new();

    let report = run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &records,
        1,
    )
    .await
    .unwrap();

    assert_eq!(fake.created(), ["b"]);
    assert_eq!(report.copied, 1);
    assert!(
        !journal.iter().any(|r| matches!(r, Record::Plan { .. })),
        "a resumed run does not write a second plan record"
    );
}

#[tokio::test]
pub(super) async fn an_unrecorded_copy_with_no_match_is_copied_again() {
    let fake = Fake {
        fail_create_named: Some("b".into()),
        ..Fake::default()
    };
    let sources = [source("a", &[]), source("b", &[])];
    let mut journal = Vec::new();

    let first = run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await;
    assert!(matches!(first, Err(ExecError::Backend(_))));
    assert_eq!(fake.created(), ["a"]);

    // The same target, healthy now: the first run's copy of `a` is still in it.
    let mut healthy = fake;
    healthy.fail_create_named = None;
    let mut second_journal = Vec::new();
    let second = run(
        &healthy,
        &mut second_journal,
        &plan(&["a", "b"], &[], &[]),
        &[id("a")],
        &sources,
        &journal,
        1,
    )
    .await;

    let report = second.expect("the healthy run copies the unlogged object again");
    assert_eq!(report.adopted, 0, "the target has no object to adopt");
    assert_eq!(healthy.created(), ["a", "b"]);
}

#[tokio::test]
pub(super) async fn a_target_that_disagrees_with_the_plan_fails_verify_and_logs_it() {
    let fake = Fake {
        drop_reference_writes: true,
        ..Fake::default()
    };
    let sources = [
        source("a", &[("linked_projects", &["b"])]),
        source("b", &[]),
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

    assert!(matches!(result, Err(ExecError::Verify(_))));
    assert!(matches!(
        journal.last(),
        Some(Record::Verify { passed: false, .. })
    ));
}
