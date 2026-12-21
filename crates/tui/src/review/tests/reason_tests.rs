use super::*;

use anyterm_core::plan::{Decision, Via};

/// `f` is a file block of `a`, the selected object.
fn review_linking_a_file() -> Review {
    let mut g = graph(vec![node("a", "src", &["f"]), node("f", "src", &[])]);
    g.set_links(oid("a"), [(oid("f"), Via::FileBlock)]);
    Review::open(g, request(&["a"]), MissingPolicy::Ask).expect("valid request")
}

fn row_of(review: &Review, id: &str) -> Row {
    review
        .rows()
        .into_iter()
        .find(|row| row.id == oid(id))
        .expect("row")
}

#[test]
pub(super) fn a_dependency_row_names_the_object_that_links_to_it() {
    let review = review_linking_a_file();
    let row = row_of(&review, "f");
    assert_eq!(row.linked_from.as_deref(), Some("a"));
    assert_eq!(row.via, vec![Via::FileBlock]);
}

#[test]
pub(super) fn the_reason_stays_after_the_row_is_answered() {
    let mut review = review_linking_a_file();
    review.decide(oid("f"), Decision::Move).expect("allowed");
    assert_eq!(row_of(&review, "f").linked_from.as_deref(), Some("a"));
}

#[test]
pub(super) fn the_selected_object_has_no_reason() {
    let review = review_linking_a_file();
    assert_eq!(row_of(&review, "a").linked_from, None);
}
