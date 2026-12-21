use super::*;

use std::collections::BTreeMap;

use crate::exec::ExecError;

#[tokio::test]
pub(super) async fn verify_passes_when_the_copy_holds_the_expected_items_in_order() {
    let fake = Fake::default();
    fake.seed_collection("new-1", &["na", "x"]);
    let sources = [collection("col", "Work", &["a", "x"])];
    let plan = plan(&["col", "a"], &["x"], &[], &[]);

    let result = verify(
        &fake,
        &plan,
        &sources,
        &copies(&[("col", "new-1"), ("a", "na")]),
    )
    .await;

    assert!(result.is_ok());
}

#[tokio::test]
pub(super) async fn verify_fails_when_the_copy_holds_fewer_items() {
    let fake = Fake::default();
    fake.seed_collection("new-1", &["nb"]);
    let sources = [collection("col", "Work", &["a", "b"])];
    let plan = plan(&["col", "a", "b"], &[], &[], &[]);

    let result = verify(
        &fake,
        &plan,
        &sources,
        &copies(&[("col", "new-1"), ("a", "na"), ("b", "nb")]),
    )
    .await;

    let Err(ExecError::Verify(detail)) = result else {
        panic!("expected a verify failure, got {result:?}");
    };
    assert!(detail.contains("new-1"), "{detail}");
    assert!(detail.contains("holds 1 items, expected 2"), "{detail}");
}

#[tokio::test]
pub(super) async fn verify_fails_when_the_same_items_are_in_another_order() {
    let fake = Fake::default();
    fake.seed_collection("new-1", &["nb", "na"]);
    let sources = [collection("col", "Work", &["a", "b"])];
    let plan = plan(&["col", "a", "b"], &[], &[], &[]);

    let result = verify(
        &fake,
        &plan,
        &sources,
        &copies(&[("col", "new-1"), ("a", "na"), ("b", "nb")]),
    )
    .await;

    assert!(matches!(result, Err(ExecError::Verify(_))));
}

#[tokio::test]
pub(super) async fn verify_ignores_collections_the_plan_does_not_move() {
    let fake = Fake::default();
    let sources = [collection("col", "Work", &["a"])];
    let plan = plan(&[], &["col"], &[], &[]);

    let result = verify(&fake, &plan, &sources, &BTreeMap::new()).await;

    assert!(result.is_ok());
}
