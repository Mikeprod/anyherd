use super::*;

use crate::bin_flow::tests::fake::Fake;

/// Object `x` is absent from `here`, and `other` answers `status` for it.
fn fake_answering(status: u16) -> Fake {
    Fake {
        statuses: vec![
            ("here".into(), "x".into(), 404),
            ("other".into(), "x".into(), status),
        ],
        ..Fake::default()
    }
}

#[tokio::test]
async fn an_object_deleted_for_good_in_another_opened_space_is_gone() {
    let fake = fake_answering(410);
    let located = locate(
        &fake,
        &SpaceId::new("here"),
        &ObjectId::new("x"),
        &[(SpaceId::new("other"), "Other".to_owned())],
    )
    .await
    .expect("the preview is not refused");
    assert!(matches!(located, Located::Gone), "not gone");
}

#[tokio::test]
async fn a_mention_in_another_space_is_in_the_bin_when_it_is_archived_there() {
    let fake = Fake {
        statuses: vec![("here".into(), "x".into(), 404)],
        archived: vec![("other".into(), "x".into())],
        ..Fake::default()
    };
    let archived = in_bin(
        &fake,
        &SpaceId::new("here"),
        &ObjectId::new("x"),
        &[(SpaceId::new("other"), "Other".to_owned())],
    )
    .await
    .expect("the preview is not refused");
    assert!(
        archived,
        "the object in the other space's Bin is not in a Bin"
    );
}

#[tokio::test]
async fn an_object_deleted_for_good_is_not_in_the_bin() {
    let fake = fake_answering(410);
    let archived = in_bin(
        &fake,
        &SpaceId::new("here"),
        &ObjectId::new("x"),
        &[(SpaceId::new("other"), "Other".to_owned())],
    )
    .await
    .expect("the preview is not refused");
    assert!(!archived, "a deleted object is in a Bin");
}

#[tokio::test]
async fn an_object_absent_from_every_opened_space_is_unknown() {
    let fake = fake_answering(404);
    let located = locate(
        &fake,
        &SpaceId::new("here"),
        &ObjectId::new("x"),
        &[(SpaceId::new("other"), "Other".to_owned())],
    )
    .await
    .expect("the preview is not refused");
    assert!(matches!(located, Located::Unknown), "not unknown");
}
