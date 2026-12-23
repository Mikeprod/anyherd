use super::*;

use anyherd_core::PropertyValue;

/// A moved task with a body and a checked box, for the content checks.
fn moved_with_content(value: &str) -> Copyable {
    let mut task = source(value, &[]);
    task.markdown = "Alpha body.".into();
    task.blocks = markdown_blocks("Alpha body.");
    task.scalars
        .insert("done".to_owned(), PropertyValue::Checkbox(true));
    task
}

#[tokio::test]
pub(super) async fn a_copy_with_a_different_body_fails_verify_and_logs_it() {
    let fake = Fake {
        alter_copies: true,
        ..Fake::default()
    };
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[moved_with_content("a")],
        &[],
        1,
    )
    .await;

    let Err(ExecError::Verify(detail)) = result else {
        panic!("expected a verify failure, got {result:?}");
    };
    assert!(detail.contains("body differs"), "{detail}");
    assert!(matches!(
        journal.last(),
        Some(Record::Verify { passed: false, .. })
    ));
}

#[tokio::test]
pub(super) async fn a_copy_with_a_different_value_fails_verify() {
    let fake = Fake {
        alter_copies: true,
        ..Fake::default()
    };
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[moved_with_content("a")],
        &[],
        1,
    )
    .await;

    let Err(ExecError::Verify(detail)) = result else {
        panic!("expected a verify failure, got {result:?}");
    };
    assert!(detail.contains("property done is not true"), "{detail}");
}

#[tokio::test]
pub(super) async fn a_copy_that_matches_its_body_and_values_passes_verify() {
    let fake = Fake::default();
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[moved_with_content("a")],
        &[],
        1,
    )
    .await;

    assert!(result.is_ok(), "{result:?}");
    assert!(matches!(
        journal.last(),
        Some(Record::Verify { passed: true, .. })
    ));
}
