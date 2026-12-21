use super::*;

#[test]
pub(super) fn the_move_policy_moves_every_undecided_dependency() {
    let g = graph(vec![
        node("a", "src", &["b"]),
        node("b", "src", &["c"]),
        node("c", "src", &[]),
    ]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Move);
    assert_eq!(ids(&p.to_move), ["a", "b", "c"]);
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn the_reference_policy_keeps_undecided_dependencies() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let p = run(
        &g,
        &request(&["a"]),
        &Decisions::new(),
        MissingPolicy::Reference,
    );
    assert_eq!(ids(&p.references), ["b"]);
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn the_drop_policy_drops_undecided_dependencies() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Drop);
    assert_eq!(ids(&p.dropped), ["b"]);
}

#[test]
pub(super) fn an_explicit_decision_overrides_the_policy() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let d = decisions(&[("b", Decision::Reference)]);
    let p = run(&g, &request(&["a"]), &d, MissingPolicy::Move);
    assert_eq!(ids(&p.references), ["b"]);
    assert!(p.to_move.iter().all(|id| id.as_str() != "b"));
}

#[test]
pub(super) fn no_roots_is_an_error() {
    let g = graph(vec![]);
    assert_eq!(
        plan(&g, &request(&[]), &Decisions::new(), MissingPolicy::Ask),
        Err(PlanError::NoRoots)
    );
}

#[test]
pub(super) fn an_unknown_root_is_an_error() {
    let g = graph(vec![]);
    assert_eq!(
        plan(
            &g,
            &request(&["ghost"]),
            &Decisions::new(),
            MissingPolicy::Ask
        ),
        Err(PlanError::UnknownRoot(oid("ghost")))
    );
}

#[test]
pub(super) fn roots_in_two_spaces_are_an_error() {
    let g = graph(vec![node("a", "src", &[]), node("b", "other", &[])]);
    assert_eq!(
        plan(
            &g,
            &request(&["a", "b"]),
            &Decisions::new(),
            MissingPolicy::Ask
        ),
        Err(PlanError::MixedSpaces)
    );
}

#[test]
pub(super) fn a_target_equal_to_the_source_is_an_error() {
    let g = graph(vec![node("a", "src", &[])]);
    let r = Request {
        roots: vec![oid("a")],
        target: sid("src"),
    };
    assert_eq!(
        plan(&g, &r, &Decisions::new(), MissingPolicy::Ask),
        Err(PlanError::SameSpace)
    );
}
