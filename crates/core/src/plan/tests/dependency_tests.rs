use super::*;

#[test]
pub(super) fn a_root_without_references_moves_alone() {
    let g = graph(vec![node("a", "src", &[])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(ids(&p.to_move), ["a"]);
    assert!(p.pending.is_empty());
    assert_eq!(p.source, sid("src"));
    assert_eq!(p.target, sid("target"));
}

#[test]
pub(super) fn a_source_dependency_is_pending_and_suggests_move() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(ids(&p.to_move), ["a"]);
    assert_eq!(p.pending.len(), 1);
    assert_eq!(p.pending[0].id, oid("b"));
    assert!(p.pending[0].in_source);
    assert_eq!(p.pending[0].suggested, Some(Decision::Move));
    assert_eq!(p.pending[0].referenced_by, oid("a"));
}

#[test]
pub(super) fn a_pending_dependency_lists_how_it_is_linked() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.set_links(
        oid("a"),
        [(oid("b"), Via::Property("linked_projects".into()))],
    );
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(p.pending[0].via, [Via::Property("linked_projects".into())]);
}

#[test]
pub(super) fn a_property_and_a_mention_to_one_target_list_both_ways() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.set_links(
        oid("a"),
        [
            (oid("b"), Via::Property("linked_projects".into())),
            (oid("b"), Via::Mention),
        ],
    );
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(
        p.pending[0].via,
        [Via::Property("linked_projects".into()), Via::Mention]
    );
    assert!(!p.pending[0].reference_allowed, "a property link is plain");
}

#[test]
pub(super) fn a_property_link_does_not_allow_a_reference() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert!(!p.pending[0].reference_allowed);
}

#[test]
pub(super) fn a_dependency_named_only_by_a_mention_allows_a_reference() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.set_links(oid("a"), [(oid("b"), Via::Mention)]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert!(p.pending[0].reference_allowed);
}

#[test]
pub(super) fn a_dependency_named_only_by_a_body_link_allows_a_reference() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.set_links(oid("a"), [(oid("b"), Via::BodyLink)]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert!(p.pending[0].reference_allowed);
}

#[test]
pub(super) fn a_body_link_and_a_mention_to_one_object_allow_a_reference() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.set_links(
        oid("a"),
        [(oid("b"), Via::Mention), (oid("b"), Via::BodyLink)],
    );
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert!(p.pending[0].reference_allowed);
}

#[test]
pub(super) fn a_mention_that_is_also_a_property_link_does_not_allow_a_reference() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.set_links(oid("a"), [(oid("b"), Via::Mention)]);
    // A second moved object links to b as a property: the plain link wins.
    g.insert(node("c", "src", &["b"]));
    let p = run(
        &g,
        &request(&["a", "c"]),
        &Decisions::new(),
        MissingPolicy::Ask,
    );
    assert!(!p.pending[0].reference_allowed);
}

#[test]
pub(super) fn an_archived_dependency_is_dropped_without_a_question() {
    let mut g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    g.mark_archived(oid("b"));
    let p = run(
        &g,
        &request(&["a"]),
        &decisions(&[("b", Decision::Move)]),
        MissingPolicy::Ask,
    );
    assert!(p.pending.is_empty(), "the Bin object is not asked about");
    assert_eq!(p.dropped, vec![oid("b")]);
    assert_eq!(p.in_bin, vec![oid("b")]);
    assert!(
        !p.to_move.contains(&oid("b")),
        "an explicit Move does not bring it back"
    );
}

#[test]
pub(super) fn a_selected_bin_object_is_left_out_and_never_moved() {
    let mut g = graph(vec![node("a", "src", &[])]);
    g.mark_archived(oid("a"));
    let p = run(
        &g,
        &request(&["a"]),
        &decisions(&[("a", Decision::Move)]),
        MissingPolicy::Ask,
    );
    assert!(
        p.to_move.is_empty(),
        "a Bin object is not moved, even as a root"
    );
    assert_eq!(p.in_bin, vec![oid("a")]);
    assert!(p.pending.is_empty());
}

#[test]
pub(super) fn a_held_dependency_leaves_the_move_and_its_link_is_dropped() {
    let g = graph(vec![node("a", "src", &["b"]), node("b", "src", &[])]);
    let p = run(
        &g,
        &request(&["a"]),
        &decisions(&[("b", Decision::Move)]),
        MissingPolicy::Ask,
    );
    let roots = vec![oid("a")];
    let (held, kept) = hold_out(&p, &roots, &[oid("b")]);
    assert_eq!(ids(&held.to_move), ["a"]);
    assert_eq!(ids(&held.dropped), ["b"]);
    assert_eq!(kept, roots);
}

#[test]
pub(super) fn a_held_root_is_taken_out_of_the_roots() {
    let g = graph(vec![node("a", "src", &[])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    let (held, kept) = hold_out(&p, &[oid("a")], &[oid("a")]);
    assert!(held.to_move.is_empty());
    assert!(kept.is_empty());
}

#[test]
pub(super) fn an_other_space_dependency_is_pending_and_suggests_move() {
    let g = graph(vec![node("a", "src", &["c"]), node("c", "other", &[])]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(p.pending.len(), 1);
    assert!(!p.pending[0].in_source);
    assert_eq!(p.pending[0].suggested, Some(Decision::Move));
}

#[test]
pub(super) fn a_template_dependency_is_pending_with_no_suggestion() {
    let mut template = node("t", "src", &[]);
    template.type_key = "template".to_string();
    let g = graph(vec![node("a", "src", &["t"]), template]);
    let p = run(&g, &request(&["a"]), &Decisions::new(), MissingPolicy::Ask);
    assert_eq!(p.pending.len(), 1);
    assert_eq!(p.pending[0].suggested, None, "the user decides a template");
}
