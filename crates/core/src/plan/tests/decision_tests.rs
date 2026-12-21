use super::*;

#[test]
pub(super) fn a_decided_reference_the_graph_lacks_is_kept_without_a_fetch() {
    let g = graph(vec![node("a", "src", &["far"])]);
    let p = run(
        &g,
        &request(&["a"]),
        &decisions(&[("far", Decision::Reference)]),
        MissingPolicy::Ask,
    );
    assert_eq!(ids(&p.references), ["far"]);
    assert!(p.needs_fetch.is_empty());
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn a_move_decision_adds_the_dependency_and_its_own_references() {
    let g = graph(vec![
        node("a", "src", &["b"]),
        node("b", "src", &["c"]),
        node("c", "src", &[]),
    ]);
    let d = decisions(&[("b", Decision::Move)]);
    let p = run(&g, &request(&["a"]), &d, MissingPolicy::Ask);
    assert_eq!(ids(&p.to_move), ["a", "b"]);
    // c is newly reachable and is still undecided.
    assert_eq!(p.pending.len(), 1);
    assert_eq!(p.pending[0].id, oid("c"));
    assert_eq!(p.pending[0].referenced_by, oid("b"));
}

#[test]
pub(super) fn a_dependency_already_in_target_is_kept_and_not_pending() {
    let g = graph(vec![node("a", "src", &["t"]), node("t", "target", &[])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(ids(&p.already_in_target), ["t"]);
    assert!(p.pending.is_empty());
    assert_eq!(ids(&p.to_move), ["a"]);
}

#[test]
pub(super) fn a_reference_decision_keeps_the_link_without_moving() {
    let g = graph(vec![
        node("a", "src", &["b"]),
        node("b", "src", &["c"]),
        node("c", "src", &[]),
    ]);
    let d = decisions(&[("b", Decision::Reference)]);
    let p = run(&g, &request(&["a"]), &d, MissingPolicy::Ask);
    assert_eq!(ids(&p.to_move), ["a"]);
    assert_eq!(ids(&p.references), ["b"]);
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn a_drop_decision_records_the_dropped_link() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let d = decisions(&[("b", Decision::Drop)]);
    let p = run(&g, &request(&["a"]), &d, MissingPolicy::Ask);
    assert_eq!(ids(&p.dropped), ["b"]);
    assert_eq!(ids(&p.to_move), ["a"]);
}

#[test]
pub(super) fn a_cycle_terminates_and_each_object_moves_once() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &["a"])]);
    let d = decisions(&[("b", Decision::Move)]);
    let p = run(&g, &request(&["a"]), &d, MissingPolicy::Ask);
    assert_eq!(ids(&p.to_move), ["a", "b"]);
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn a_root_referenced_by_another_root_is_listed_once() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let p = run(
        &g,
        &request(&["a", "b"]),
        &Decisions::new(),
        MissingPolicy::Ask,
    );
    assert_eq!(ids(&p.to_move), ["a", "b"]);
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn a_dependency_shared_by_two_objects_is_pending_once() {
    let g = graph(vec![
        node("a", "src", &["c"]),
        node("b", "src", &["c"]),
        node("c", "src", &[]),
    ]);
    let p = run(
        &g,
        &request(&["a", "b"]),
        &Decisions::new(),
        MissingPolicy::Ask,
    );
    assert_eq!(p.pending.len(), 1);
    assert_eq!(p.pending[0].referenced_by, oid("a"));
}

#[test]
pub(super) fn an_unknown_reference_is_reported_for_fetching() {
    let g = graph(vec![node("a", "src", &["ghost"])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(ids(&p.needs_fetch), ["ghost"]);
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn a_root_already_in_target_is_not_moved() {
    let g = graph(vec![node("a", "target", &[]), node("b", "src", &[])]);
    let p = run(
        &g,
        &request(&["a", "b"]),
        &Decisions::new(),
        MissingPolicy::Ask,
    );
    assert_eq!(ids(&p.already_in_target), ["a"]);
    assert_eq!(ids(&p.to_move), ["b"]);
}
