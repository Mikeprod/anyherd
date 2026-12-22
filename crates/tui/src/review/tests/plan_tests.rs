use super::*;

use anyherd_core::plan::{Decision, MissingPolicy, PlanError};

#[test]
pub(super) fn open_lists_undecided_dependencies_with_a_suggestion() {
    let review = open(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
    );
    let rows = review.rows();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].root, "the selected object is listed first");
    assert_eq!(rows[1].id, oid("b"));
    assert_eq!(rows[1].decision, None);
    assert_eq!(rows[1].suggested, Some(Decision::Move));
}

#[test]
pub(super) fn a_template_is_never_suggested_as_move_in_the_review() {
    let mut template = node("t", "src", &[]);
    template.type_key = "template".to_string();
    let mut review = Review::open(
        graph(vec![node("a", "src", &["t"]), template]),
        request(&["a"]),
        MissingPolicy::Ask,
    )
    .expect("valid request");
    let pending = review
        .rows()
        .into_iter()
        .find(|row| row.id == oid("t"))
        .expect("the template is listed");
    assert_eq!(pending.suggested, None, "undecided, no suggestion");
    review.decide(oid("t"), Decision::Move).expect("allowed");
    let decided = review
        .rows()
        .into_iter()
        .find(|row| row.id == oid("t"))
        .expect("the template is listed");
    assert_eq!(decided.decision, Some(Decision::Move));
    assert_eq!(
        decided.suggested, None,
        "a decided template has no suggestion"
    );
}

#[test]
pub(super) fn counts_match_the_plan() {
    let review = open(
        vec![
            node("a", "src", &["b", "t"]),
            node("b", "src", &[]),
            node("t", "target", &[]),
        ],
        &["a"],
    );
    assert_eq!(
        review.counts(),
        Counts {
            to_move: 1,
            already_in_target: 1,
            references: 0,
            dropped: 0,
            in_bin: 0,
            pending: 1,
            needs_fetch: 0,
        }
    );
}

#[test]
pub(super) fn a_move_answer_reveals_the_next_layer() {
    let mut review = open(
        vec![
            node("a", "src", &["b"]),
            node("b", "src", &["c"]),
            node("c", "src", &[]),
        ],
        &["a"],
    );
    review
        .decide(oid("b"), Decision::Move)
        .expect("a move is always allowed");
    // a is selected, c is undecided, b is answered Move.
    assert_eq!(row_ids(&review), ["a", "c", "b"]);
    assert_eq!(review.counts().to_move, 2);
}

#[test]
pub(super) fn an_object_in_the_bin_is_dropped_and_its_answer_cannot_change() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.mark_archived(oid("b"));
    let mut review = Review::open(g, request(&["a"]), MissingPolicy::Ask).expect("valid request");
    review.decide(oid("b"), Decision::Move).expect("allowed");
    let rows = review.rows();
    let bin_row = rows
        .iter()
        .find(|row| row.id == oid("b"))
        .expect("the row is listed");
    assert_eq!(bin_row.decision, Some(Decision::Drop));
    assert_eq!(review.counts().pending, 0);
}

#[test]
pub(super) fn a_bin_link_is_counted_apart_from_the_drop_total() {
    let mut g = graph(vec![
        node("a", "src", &["b", "c"]),
        node("b", "src", &[]),
        node("c", "src", &[]),
    ]);
    g.mark_archived(oid("b"));
    let mut review = Review::open(g, request(&["a"]), MissingPolicy::Ask).expect("valid request");
    review.decide(oid("c"), Decision::Drop).expect("allowed");
    assert_eq!(review.counts().in_bin, 1);
    assert_eq!(review.counts().dropped, 1);
}

#[test]
pub(super) fn a_decided_reference_row_keeps_its_answer() {
    let mut review = open_with_mentions(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
        &[("a", &["b"])],
    );
    review
        .decide(oid("b"), Decision::Reference)
        .expect("a mention may keep a reference");
    let rows = review.rows();
    assert_eq!(rows[1].decision, Some(Decision::Reference));
    assert_eq!(review.counts().references, 1);
    assert_eq!(review.counts().to_move, 1);
}

#[test]
pub(super) fn changing_an_answer_plans_again() {
    let mut review = open(
        vec![node("a", "src", &["b"]), node("b", "src", &[])],
        &["a"],
    );
    review.decide(oid("b"), Decision::Drop).expect("allowed");
    assert_eq!(review.counts().dropped, 1);
    review.decide(oid("b"), Decision::Move).expect("allowed");
    assert_eq!(review.counts().dropped, 0);
    assert_eq!(review.counts().to_move, 2);
}

#[test]
pub(super) fn a_fetched_object_resolves_needs_fetch() {
    let mut review = open(vec![node("a", "src", &["ghost"])], &["a"]);
    assert_eq!(review.counts().needs_fetch, 1);
    review.add_node(node("ghost", "src", &[]));
    assert_eq!(review.counts().needs_fetch, 0);
    assert_eq!(row_ids(&review), ["a", "ghost"]);
}

#[test]
pub(super) fn open_reports_an_invalid_request() {
    let result = Review::open(graph(vec![]), request(&[]), MissingPolicy::Ask);
    assert_eq!(result, Err(PlanError::NoRoots));
}
