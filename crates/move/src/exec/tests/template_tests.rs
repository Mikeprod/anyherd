use super::*;

use crate::exec::TemplateData;

/// A moved template with its name, type, body (one paragraph per text), and whether
/// it is its type's default in the source.
pub(super) fn template(
    value: &str,
    name: &str,
    template_for: &str,
    texts: &[&str],
    is_default: bool,
) -> Copyable {
    let mut copy = source(value, &[]);
    copy.type_key = "template".into();
    copy.name = name.into();
    copy.markdown = texts.join("\n");
    copy.template = Some(TemplateData {
        template_for: template_for.into(),
        blocks: paragraphs(texts),
        is_default,
    });
    copy
}

#[tokio::test]
pub(super) async fn a_moved_template_is_copied_and_the_task_points_at_the_copy() {
    let fake = Fake::default();
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a", "t"], &[], &[]),
        &[id("a")],
        &[
            source("a", &[("source_object", &["t"])]),
            template("t", "Weekly", "task", &["Agenda"], false),
        ],
        &[],
        1,
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    assert!(fake.created().contains(&"Weekly".to_owned()));
    let copy_task = copy_named(&journal, "a");
    let copy_template = copy_named(&journal, "t");
    assert_eq!(
        fake.refs_of(&copy_task, "source_object"),
        Some(vec![id(&copy_template)])
    );
}

#[tokio::test]
pub(super) async fn templates_are_copied_before_any_object_even_when_the_object_comes_first() {
    let fake = Fake::default();
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a", "t"], &[], &[]),
        &[id("a")],
        &[
            source("a", &[("source_object", &["t"])]),
            template("t", "Weekly", "task", &["Agenda"], true),
        ],
        &[],
        1,
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    let template_copy = journal
        .iter()
        .position(|record| matches!(record, Record::Copy { old, .. } if old == "t"))
        .expect("the template was copied");
    let object_intent = journal
        .iter()
        .position(|record| matches!(record, Record::CopyIntent { old, .. } if old == "a"))
        .expect("the object was started");
    assert!(
        template_copy < object_intent,
        "the template is copied before the object starts"
    );
    assert_eq!(
        fake.default_of("task"),
        Some(id(&copy_named(&journal, "t"))),
        "the default is set before the objects are copied"
    );
}

#[tokio::test]
pub(super) async fn an_identical_template_in_the_target_is_reused_not_copied() {
    let fake = Fake::default();
    fake.seed_template(
        "dst",
        "d1",
        "Weekly",
        "task",
        paragraphs(&["Agenda"]),
        false,
    );
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a", "t"], &[], &[]),
        &[id("a")],
        &[
            source("a", &[("source_object", &["t"])]),
            template("t", "Weekly", "task", &["Agenda"], false),
        ],
        &[],
        1,
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    assert_eq!(fake.created(), ["a"], "the template was not copied again");
    let copy_task = copy_named(&journal, "a");
    assert_eq!(
        fake.refs_of(&copy_task, "source_object"),
        Some(vec![id("d1")])
    );
}

#[tokio::test]
pub(super) async fn a_default_template_becomes_the_default_of_the_target_type() {
    let fake = Fake::default();
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["t"], &[], &[]),
        &[id("t")],
        &[template("t", "Weekly", "task", &["Agenda"], true)],
        &[],
        1,
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    assert_eq!(
        fake.default_of("task"),
        Some(id(&copy_named(&journal, "t")))
    );
}

#[tokio::test]
pub(super) async fn a_template_that_is_not_the_default_leaves_the_target_default_alone() {
    let fake = Fake::default();
    fake.seed_template("dst", "d2", "Old", "task", paragraphs(&["Old body"]), true);
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["t"], &[], &[]),
        &[id("t")],
        &[template("t", "Weekly", "task", &["Agenda"], false)],
        &[],
        1,
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    assert_eq!(fake.default_of("task"), Some(id("d2")));
}

#[tokio::test]
pub(super) async fn a_conflicting_template_is_copied_as_new_when_the_user_confirms_it() {
    let fake = Fake::default();
    fake.seed_template("dst", "d1", "Weekly", "task", paragraphs(&["Other"]), false);
    let mut journal = Vec::new();

    let result = run_confirmed(
        &fake,
        &mut journal,
        &plan(&["t"], &[], &[]),
        &[id("t")],
        &[template("t", "Weekly", "task", &["Agenda"], false)],
        &[],
        &[id("t")],
        1,
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    assert_eq!(fake.created(), ["Weekly"]);
    assert_ne!(copy_named(&journal, "t"), "d1");
}

#[tokio::test]
pub(super) async fn a_conflicting_template_is_listed_with_both_bodies() {
    let fake = Fake::default();
    fake.seed_template("dst", "d1", "Weekly", "task", paragraphs(&["Other"]), false);

    let conflicts = find_template_conflicts(
        &fake,
        &plan(&["t"], &[], &[]),
        &[template("t", "Weekly", "task", &["Agenda"], false)],
    )
    .await
    .unwrap();

    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts[0].name, "Weekly");
    assert_eq!(conflicts[0].moved, "Agenda");
    assert_eq!(conflicts[0].there, "Other");
    assert!(fake.created().is_empty(), "listing writes nothing");
}
