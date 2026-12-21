use super::*;

use anyterm_core::plan::Decision;

use crossterm::event::KeyCode;

/// `f` is reachable only through `b`, which stays undecided until it is answered Move.
fn review_with_a_hidden_file() -> Review {
    open(
        vec![node("a", "src", &["b"]), node("b", "src", &["f"])],
        &["a"],
    )
}

#[test]
pub(super) fn a_move_that_reveals_an_unread_dependency_asks_for_it_once() {
    let mut review = review_with_a_hidden_file();
    assert!(
        review.ids_to_fetch().is_empty(),
        "b is undecided, so f is not reached"
    );
    review.decide(oid("b"), Decision::Move).expect("allowed");
    assert_eq!(review.ids_to_fetch(), vec![oid("f")]);
    assert!(
        review.ids_to_fetch().is_empty(),
        "a read in flight is not asked again"
    );
}

#[test]
pub(super) fn a_fetched_node_resolves_the_unread_dependency() {
    let mut review = review_with_a_hidden_file();
    review.decide(oid("b"), Decision::Move).expect("allowed");
    let _ = review.ids_to_fetch();
    review.add_fetched(vec![node("f", "src", &[])], vec![], vec![], vec![], vec![]);
    assert_eq!(review.counts().needs_fetch, 0);
    assert!(review.ids_to_fetch().is_empty());
}

#[test]
pub(super) fn a_missing_fetched_dependency_is_left_for_the_user_and_cannot_be_moved() {
    let mut review = review_with_a_hidden_file();
    review.decide(oid("b"), Decision::Move).expect("allowed");
    let _ = review.ids_to_fetch();
    review.add_fetched(vec![], vec![], vec![], vec![oid("f")], vec![]);
    assert_eq!(review.counts().needs_fetch, 0);
    let row = review
        .rows()
        .into_iter()
        .find(|row| row.id == oid("f"))
        .expect("f has a row");
    assert_eq!(row.decision, None);
    assert!(!row.may_move, "the source could not read it");
}

#[test]
pub(super) fn a_failed_read_lets_the_next_key_ask_again() {
    let mut review = review_with_a_hidden_file();
    review.decide(oid("b"), Decision::Move).expect("allowed");
    assert_eq!(review.ids_to_fetch(), vec![oid("f")]);
    review.fetch_failed();
    assert_eq!(review.ids_to_fetch(), vec![oid("f")]);
}

#[test]
pub(super) fn the_source_is_the_space_of_the_selected_objects() {
    let review = review_with_a_hidden_file();
    assert_eq!(review.source(), Some(SpaceId::new("src")));
}

#[test]
pub(super) fn answering_move_asks_the_source_for_the_file_it_reveals() {
    let mut state = state_with(review_with_a_hidden_file());
    // The cursor opens on the first undecided row, which is b.
    crate::review::on_key(&mut state, press(KeyCode::Char('m')));
    assert_eq!(
        crate::move_flow::fetch_for_review(&mut state),
        vec![crate::update::Cmd::ReadMoveNodes {
            space: SpaceId::new("src"),
            ids: vec![oid("f")],
        }]
    );
}

#[test]
pub(super) fn the_reply_resolves_the_file_in_the_open_review() {
    let mut state = state_with(review_with_a_hidden_file());
    crate::review::on_key(&mut state, press(KeyCode::Char('m')));
    let _ = crate::move_flow::fetch_for_review(&mut state);
    let cmds = crate::move_flow::on_review_fetched(
        &mut state,
        SpaceId::new("src"),
        Ok(vec![node("f", "src", &[])]),
        vec![],
        vec![],
        vec![],
        vec![],
    );
    assert!(cmds.is_empty());
    assert_eq!(
        state.review.as_ref().map(|r| r.counts().needs_fetch),
        Some(0)
    );
}
