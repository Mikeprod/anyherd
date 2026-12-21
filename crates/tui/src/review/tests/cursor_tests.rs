use super::*;

use anyterm_core::plan::Decision;

use crossterm::event::KeyCode;

#[test]
pub(super) fn the_cursor_moves_and_stays_in_range() {
    let mut review = open(
        vec![
            node("a", "src", &["b", "c"]),
            node("b", "src", &[]),
            node("c", "src", &[]),
        ],
        &["a"],
    );
    review.move_cursor(2);
    assert_eq!(review.highlighted().map(|r| r.id), Some(oid("c")));
    review.move_cursor(5);
    assert_eq!(review.cursor(), 2);
    review.move_cursor(-9);
    assert_eq!(review.cursor(), 0);
}

#[test]
pub(super) fn the_cursor_is_kept_in_range_when_rows_shrink() {
    let mut review = open(
        vec![
            node("a", "src", &["b", "c"]),
            node("b", "src", &[]),
            node("c", "src", &[]),
        ],
        &["a"],
    );
    review.move_cursor(2);
    // c moves out of the pending rows, so the cursor has to come back in range.
    review.decide(oid("c"), Decision::Move).expect("allowed");
    assert_eq!(row_ids(&review), ["a", "b", "c"]);
    assert_eq!(review.cursor(), 2);
}

#[test]
pub(super) fn escape_closes_the_review() {
    let mut state = state_with(open(vec![node("a", "src", &[])], &["a"]));
    on_key(&mut state, press(KeyCode::Esc));
    assert!(state.review.is_none());
}

#[test]
pub(super) fn jk_move_the_cursor_and_other_keys_do_nothing() {
    let review = open(
        vec![
            node("a", "src", &["b", "c"]),
            node("b", "src", &[]),
            node("c", "src", &[]),
        ],
        &["a"],
    );
    let mut state = state_with(review);
    // The cursor opens on the first dependency, past the selected object.
    assert_eq!(state.review.as_ref().map(Review::cursor), Some(1));
    on_key(&mut state, press(KeyCode::Char('j')));
    assert_eq!(state.review.as_ref().map(Review::cursor), Some(2));
    let before = state.review.clone();
    on_key(&mut state, press(KeyCode::Enter));
    assert_eq!(state.review, before);
}

#[test]
pub(super) fn unselecting_a_selected_object_removes_it_from_the_move() {
    let mut review = open(
        vec![node("a", "src", &[]), node("x", "src", &[])],
        &["a", "x"],
    );
    review
        .unselect_root(&oid("a"))
        .expect("two selected objects");
    assert_eq!(row_ids(&review), ["x"]);
    assert_eq!(review.counts().to_move, 1);
}

#[test]
pub(super) fn the_last_selected_object_cannot_be_unselected() {
    let mut review = open(vec![node("a", "src", &[])], &["a"]);
    assert!(review.unselect_root(&oid("a")).is_err());
    assert_eq!(row_ids(&review), ["a"]);
}

#[test]
pub(super) fn u_on_a_selected_object_unselects_it_in_the_review_and_the_list() {
    let review = open(
        vec![node("a", "src", &[]), node("x", "src", &[])],
        &["a", "x"],
    );
    let mut state = state_with(review);
    state.selected.insert(oid("a"));
    state.selected.insert(oid("x"));
    on_key(&mut state, press(KeyCode::Char('u')));
    assert!(!state.selected.contains(&oid("a")));
    assert!(state.selected.contains(&oid("x")));
    assert_eq!(row_ids(state.review.as_ref().unwrap()), ["x"]);
}

#[test]
pub(super) fn capital_u_takes_back_the_answers_and_keeps_the_selection() {
    let review = open(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
    );
    let mut state = state_with(review);
    state.selected.insert(oid("a"));
    on_key(&mut state, press(KeyCode::Char('j')));
    on_key(&mut state, press(KeyCode::Char('m')));
    assert_eq!(state.review.as_ref().unwrap().counts().pending, 0);
    on_key(&mut state, press(KeyCode::Char('U')));
    assert_eq!(state.review.as_ref().unwrap().counts().pending, 1);
    assert_eq!(row_ids(state.review.as_ref().unwrap()), ["a", "b"]);
    assert!(state.selected.contains(&oid("a")));
}

#[test]
pub(super) fn u_on_an_answered_dependency_takes_the_answer_back() {
    let review = open(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
    );
    let mut state = state_with(review);
    on_key(&mut state, press(KeyCode::Char('j')));
    on_key(&mut state, press(KeyCode::Char('m')));
    assert_eq!(state.review.as_ref().unwrap().counts().pending, 0);
    on_key(&mut state, press(KeyCode::Char('u')));
    assert_eq!(state.review.as_ref().unwrap().counts().pending, 1);
}

#[test]
pub(super) fn u_on_the_last_selected_object_shows_a_notice() {
    let mut state = state_with(open(vec![node("a", "src", &[])], &["a"]));
    on_key(&mut state, press(KeyCode::Char('u')));
    assert!(state.review.is_some());
    assert!(state.notice.as_deref().unwrap().contains("at least one"));
}
