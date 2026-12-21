use super::*;

use std::collections::BTreeMap;

use crate::exec::ExecError;

#[tokio::test]
pub(super) async fn the_copy_holds_the_copies_of_its_items_in_the_source_order() {
    let fake = Fake::default();
    let source = collection("col", "Work", &["b", "a"]);
    let plan = plan(&["col", "a", "b"], &[], &[], &[]);

    let new = create_copy(&fake, &plan, &source, &copies(&[("a", "na"), ("b", "nb")]))
        .await
        .unwrap();

    assert_eq!(new, id("new-1"));
    assert_eq!(
        fake.made(),
        vec![(id("new-1"), ("Work".to_owned(), vec![id("nb"), id("na")]))]
    );
}

#[tokio::test]
pub(super) async fn an_item_kept_in_the_target_keeps_its_own_id() {
    let fake = Fake::default();
    let source = collection("col", "Work", &["x", "a"]);
    let plan = plan(&["col", "a"], &["x"], &[], &[]);

    create_copy(&fake, &plan, &source, &copies(&[("a", "na")]))
        .await
        .unwrap();

    assert_eq!(fake.made()[0].1 .1, vec![id("x"), id("na")]);
}

#[tokio::test]
pub(super) async fn a_dropped_item_is_left_out_of_the_copy() {
    let fake = Fake::default();
    let source = collection("col", "Work", &["a", "d", "b"]);
    let plan = plan(&["col", "a", "b"], &[], &["d"], &[]);

    create_copy(&fake, &plan, &source, &copies(&[("a", "na"), ("b", "nb")]))
        .await
        .unwrap();

    assert_eq!(fake.made()[0].1 .1, vec![id("na"), id("nb")]);
}

#[tokio::test]
pub(super) async fn an_empty_collection_is_copied_with_no_items() {
    let fake = Fake::default();
    let source = collection("col", "Empty", &[]);
    let plan = plan(&["col"], &[], &[], &[]);

    let new = create_copy(&fake, &plan, &source, &BTreeMap::new())
        .await
        .unwrap();

    assert_eq!(fake.made(), vec![(new, ("Empty".to_owned(), vec![]))]);
}

#[tokio::test]
pub(super) async fn an_item_the_plan_does_not_place_is_refused_before_the_create() {
    let fake = Fake::default();
    let source = collection("col", "Work", &["z"]);
    let plan = plan(&["col"], &[], &[], &[]);

    let result = create_copy(&fake, &plan, &source, &BTreeMap::new()).await;

    assert!(matches!(
        result,
        Err(ExecError::Unplanned { ref target, .. }) if *target == id("z")
    ));
    assert!(fake.made().is_empty());
}

#[tokio::test]
pub(super) async fn an_item_to_move_without_a_copy_is_refused() {
    let fake = Fake::default();
    let source = collection("col", "Work", &["m"]);
    let plan = plan(&["col", "m"], &[], &[], &[]);

    let result = create_copy(&fake, &plan, &source, &BTreeMap::new()).await;

    assert!(matches!(result, Err(ExecError::NoCopy(_))));
    assert!(fake.made().is_empty());
}

#[tokio::test]
pub(super) async fn an_item_that_stays_in_the_source_is_refused() {
    let fake = Fake::default();
    let source = collection("col", "Work", &["r"]);
    let plan = plan(&["col"], &[], &[], &["r"]);

    let result = create_copy(&fake, &plan, &source, &BTreeMap::new()).await;

    assert!(matches!(result, Err(ExecError::KeptLink { .. })));
    assert!(fake.made().is_empty());
}
