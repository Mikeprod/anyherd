use super::*;

use super::template_tests::template;

#[tokio::test]
pub(super) async fn a_same_name_template_with_other_content_is_refused_before_any_write() {
    let fake = Fake::default();
    fake.seed_template("dst", "d1", "Weekly", "task", paragraphs(&["Other"]), false);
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

    assert!(
        matches!(
            &result,
            Err(ExecError::TemplateDiffers { name, type_key })
                if name == "Weekly" && type_key == "task"
        ),
        "{result:?}"
    );
    assert!(fake.created().is_empty());
    assert!(journal.is_empty());
}

#[tokio::test]
pub(super) async fn a_default_without_an_answer_is_refused_and_nothing_is_written() {
    let fake = Fake::default();
    fake.seed_template("dst", "d2", "Old", "task", paragraphs(&["Old body"]), true);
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

    assert!(
        matches!(
            &result,
            Err(ExecError::DefaultUndecided { current, name, .. })
                if current == "Old" && name == "Weekly"
        ),
        "{result:?}"
    );
    assert!(fake.created().is_empty());
    assert!(journal.is_empty());
    assert_eq!(fake.default_of("task"), Some(id("d2")));
}
