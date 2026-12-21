use super::*;

use super::template_tests::template;

/// A move of one default template into a target whose default for `task` is "Old".
fn sources() -> Vec<Copyable> {
    vec![template("t", "Weekly", "task", &["Agenda"], true)]
}

fn seeded() -> Fake {
    let fake = Fake::default();
    fake.seed_template("dst", "d2", "Old", "task", paragraphs(&["Old body"]), true);
    fake
}

async fn run_with(fake: &Fake, defaults: &[DefaultDecision]) -> Result<Report, ExecError> {
    let mut journal = Vec::new();
    run_decided(
        fake,
        &mut journal,
        &plan(&["t"], &[], &[]),
        &[id("t")],
        &sources(),
        &[],
        &[],
        defaults,
        1,
        &mut |_: usize, _: usize| {},
    )
    .await
}

#[tokio::test]
pub(super) async fn the_default_the_user_replaces_becomes_the_copy() {
    let fake = seeded();
    let decision = DefaultDecision {
        source: id("t"),
        current: id("d2"),
        replace: true,
    };
    let report = run_with(&fake, &[decision]).await.unwrap();
    let copy = report.copies.get(&id("t")).cloned().unwrap();
    assert_eq!(fake.default_of("task"), Some(copy));
}

#[tokio::test]
pub(super) async fn the_default_the_user_keeps_leaves_the_target_default_alone() {
    let fake = seeded();
    let decision = DefaultDecision {
        source: id("t"),
        current: id("d2"),
        replace: false,
    };
    let report = run_with(&fake, &[decision]).await.unwrap();
    assert!(report.copies.contains_key(&id("t")));
    assert_eq!(fake.default_of("task"), Some(id("d2")));
}

/// An answer given about a default that has since changed does not apply.
#[tokio::test]
pub(super) async fn an_answer_about_an_older_default_is_refused() {
    let fake = seeded();
    let decision = DefaultDecision {
        source: id("t"),
        current: id("d9"),
        replace: true,
    };
    let result = run_with(&fake, &[decision]).await;
    assert!(
        matches!(&result, Err(ExecError::DefaultUndecided { .. })),
        "{result:?}"
    );
    assert!(fake.created().is_empty());
    assert_eq!(fake.default_of("task"), Some(id("d2")));
}

#[tokio::test]
pub(super) async fn the_conflict_names_both_defaults() {
    let fake = seeded();
    let conflicts = find_default_conflicts(&fake, &plan(&["t"], &[], &[]), &sources())
        .await
        .unwrap();
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].current, id("d2"));
    assert_eq!(conflicts[0].current_name, "Old");
    assert_eq!(conflicts[0].name, "Weekly");
}
