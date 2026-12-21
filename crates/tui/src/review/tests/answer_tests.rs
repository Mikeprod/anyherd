use super::*;

use anyterm_core::plan::Decision;

use crossterm::event::KeyCode;

#[test]
pub(super) fn a_bulk_answer_covers_every_undecided_row_and_repeats_to_the_end() {
    let mut review = open(
        vec![
            node("a", "src", &["b"]),
            node("b", "src", &["c"]),
            node("c", "src", &[]),
        ],
        &["a"],
    );
    review.decide_undecided(Decision::Move);
    // b moved, which revealed c: one undecided row left.
    assert_eq!(row_ids(&review), ["a", "c", "b"]);
    review.decide_undecided(Decision::Move);
    assert_eq!(review.counts().to_move, 3);
    assert_eq!(review.counts().pending, 0);
}

#[test]
pub(super) fn a_bulk_answer_with_nothing_undecided_changes_nothing() {
    let mut review = open(vec![node("a", "src", &[])], &["a"]);
    let before = review.clone();
    review.decide_undecided(Decision::Drop);
    assert_eq!(review, before);
}

#[test]
pub(super) fn keys_answer_the_highlighted_row() {
    let review = open(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
    );
    let mut state = state_with(review);
    on_key(&mut state, press(KeyCode::Char('j')));
    on_key(&mut state, press(KeyCode::Char('d')));
    let review = state.review.as_ref().expect("review stays open");
    assert_eq!(review.counts().dropped, 1);
}

#[test]
pub(super) fn a_property_link_refuses_a_reference_and_says_why() {
    let review = open(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
    );
    let mut state = state_with(review);
    on_key(&mut state, press(KeyCode::Char('r')));
    let review = state.review.as_ref().expect("review stays open");
    assert_eq!(
        review.rows()[1].decision,
        None,
        "the answer is not recorded"
    );
    assert_eq!(review.counts().references, 0);
    assert_eq!(state.notice.as_deref(), Some(NOT_A_MENTION));
}

#[test]
pub(super) fn capital_r_leaves_a_property_link_undecided_and_says_how_many() {
    let review = open_with_mentions(
        vec![
            node("a", "src", &["b", "c"]),
            node("b", "src", &[]),
            node("c", "src", &[]),
        ],
        &["a"],
        &[("a", &["c"])],
    );
    let mut state = state_with(review);
    on_key(&mut state, press(KeyCode::Char('R')));
    let review = state.review.as_ref().expect("review stays open");
    assert_eq!(review.counts().references, 1, "only the mention is kept");
    assert_eq!(
        review.counts().pending,
        1,
        "the property link stays undecided"
    );
    assert!(state
        .notice
        .as_deref()
        .is_some_and(|text| text.starts_with("1 left undecided")));
}

#[test]
pub(super) fn capital_keys_answer_every_undecided_row() {
    let review = open_with_mentions(
        vec![
            node("a", "src", &["b", "c"]),
            node("b", "src", &[]),
            node("c", "src", &[]),
        ],
        &["a"],
        &[("a", &["b", "c"])],
    );
    let mut state = state_with(review);
    on_key(&mut state, press(KeyCode::Char('R')));
    let review = state.review.as_ref().expect("review stays open");
    assert_eq!(review.counts().references, 2);
    assert_eq!(review.counts().pending, 0);
}

#[test]
pub(super) fn clearing_an_answer_makes_the_dependency_undecided_again() {
    let mut review = open(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
    );
    review.decide(oid("b"), Decision::Move).expect("allowed");
    assert_eq!(review.counts().pending, 0);
    review.clear_decision(&oid("b"));
    assert_eq!(review.counts().pending, 1);
    assert_eq!(review.counts().to_move, 1);
}

/// A mention to an object the source could not read: Move is refused and the
/// mention stays a Reference, so the copy keeps pointing at the target's object.
#[test]
pub(super) fn a_mention_the_source_could_not_read_refuses_move_and_keeps_reference() {
    let review = open_with_mentions(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
        &[("a", &["b"])],
    );
    let mut review = review.with_unreadable(BTreeSet::from([oid("b")]));
    assert_eq!(
        review.decide(oid("b"), Decision::Move),
        Err(UNREADABLE_MOVE)
    );
    assert_eq!(review.counts().to_move, 1, "b is not moved");
    review
        .decide(oid("b"), Decision::Reference)
        .expect("allowed");
    assert_eq!(review.counts().references, 1);
}

#[test]
pub(super) fn a_bulk_move_skips_an_unreadable_mention() {
    let mut review = open_with_mentions(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
        &[("a", &["b"])],
    )
    .with_unreadable(BTreeSet::from([oid("b")]));
    assert_eq!(review.decide_undecided(Decision::Move), 1);
    assert_eq!(review.counts().pending, 1);
}

#[test]
pub(super) fn a_selected_object_ignores_answers() {
    let mut review = open(vec![node("a", "src", &[])], &["a"]);
    review.decide(oid("a"), Decision::Drop).expect("allowed");
    assert_eq!(review.counts().to_move, 1);
    assert_eq!(review.counts().dropped, 0);
}
