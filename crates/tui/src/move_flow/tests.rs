use super::*;

use std::collections::{BTreeMap, BTreeSet};

use anyherd_core::plan::{Decisions, Graph};

use crate::review::Review;

use super::setup::advance;

use anyherd_core::plan::{Decision, Node, Via};

use anyherd_core::{ObjectId, Space, SpaceId};

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::AppState;

use crate::update::Cmd;

use anyherd_core::ObjectSummary;
use crossterm::event::KeyModifiers;

fn oid(s: &str) -> ObjectId {
    ObjectId::new(s)
}

fn node(id: &str, space: &str, refs: &[&str]) -> Node {
    Node {
        id: oid(id),
        space: SpaceId::new(space),
        name: id.to_owned(),
        type_key: "task".to_owned(),
        refs: refs.iter().map(|r| oid(r)).collect(),
    }
}

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// Two spaces, "src" active, with one object `a` highlighted.
fn state_on_a() -> AppState {
    let mut state = AppState::new();
    state.spaces = crate::state::Load::Ready(vec![
        Space {
            id: SpaceId::new("src"),
            name: "Source".into(),
        },
        Space {
            id: SpaceId::new("target"),
            name: "Target".into(),
        },
    ]);
    state.objects = crate::state::Load::Ready(vec![ObjectSummary {
        id: oid("a"),
        space: SpaceId::new("src"),
        name: "a".into(),
        type_key: "task".into(),
        template_for: None,
        template_default: false,
    }]);
    state
}

/// Opens the picker and chooses the first space, returning the first read.
fn choose(state: &mut AppState) -> Vec<Cmd> {
    start(state);
    on_target_key(state, press(KeyCode::Enter))
}

#[test]
fn m_opens_the_picker_with_the_other_spaces() {
    let mut state = state_on_a();
    start(&mut state);
    let picker = state.move_target.expect("picker opens");
    assert_eq!(picker.roots, vec![oid("a")]);
    assert_eq!(picker.spaces.len(), 1);
    assert_eq!(picker.spaces[0].id, SpaceId::new("target"));
}

#[test]
fn m_without_an_object_is_refused() {
    let mut state = state_on_a();
    state.objects = crate::state::Load::Ready(vec![]);
    start(&mut state);
    assert!(state.move_target.is_none());
    assert!(state.notice.is_some());
}

#[test]
fn m_with_no_other_space_is_refused() {
    let mut state = state_on_a();
    state.spaces = crate::state::Load::Ready(vec![Space {
        id: SpaceId::new("src"),
        name: "Source".into(),
    }]);
    start(&mut state);
    assert!(state.move_target.is_none());
    assert!(state.notice.is_some());
}

#[test]
fn enter_reads_the_roots_in_the_source_space() {
    let mut state = state_on_a();
    let cmds = choose(&mut state);
    assert_eq!(
        cmds,
        vec![Cmd::ReadMoveNodes {
            space: SpaceId::new("src"),
            ids: vec![oid("a")],
        }]
    );
    assert!(state.move_target.is_none());
    assert_eq!(
        state.move_load.as_ref().map(|l| l.target.clone()),
        Some(SpaceId::new("target"))
    );
}

#[test]
fn escape_cancels_the_picker_and_the_reads() {
    let mut state = state_on_a();
    start(&mut state);
    on_target_key(&mut state, press(KeyCode::Esc));
    assert!(state.move_target.is_none());

    choose(&mut state);
    on_load_key(&mut state, press(KeyCode::Esc));
    assert!(state.move_load.is_none());
    assert!(state.review.is_none());
}

#[test]
fn a_nameless_dependency_asks_for_its_label_when_the_review_opens() {
    let mut state = state_on_a();
    choose(&mut state);
    let mut nameless = node("n", "src", &[]);
    nameless.name.clear();
    let cmds = on_nodes_loaded(
        &mut state,
        SpaceId::new("src"),
        Ok(vec![node("a", "src", &["n"]), nameless]),
    );
    assert!(state.review.is_some(), "the review opens");
    assert!(
        cmds.contains(&Cmd::LoadLabels {
            space: SpaceId::new("src"),
            ids: vec![oid("n")],
        }),
        "{cmds:?}"
    );
}

#[test]
fn a_move_with_no_links_opens_the_review_after_one_read() {
    let mut state = state_on_a();
    choose(&mut state);
    let cmds = on_nodes_loaded(
        &mut state,
        SpaceId::new("src"),
        Ok(vec![node("a", "src", &[])]),
    );
    assert!(cmds.is_empty());
    assert!(state.move_load.is_none());
    let review = state.review.expect("review opens");
    assert_eq!(review.counts().to_move, 1);
}

#[test]
fn a_missing_link_is_read_and_then_the_review_opens() {
    let mut state = state_on_a();
    choose(&mut state);
    let cmds = on_nodes_loaded(
        &mut state,
        SpaceId::new("src"),
        Ok(vec![node("a", "src", &["b"])]),
    );
    assert_eq!(
        cmds,
        vec![Cmd::ReadMoveNodes {
            space: SpaceId::new("src"),
            ids: vec![oid("b")],
        }]
    );
    let cmds = on_nodes_loaded(
        &mut state,
        SpaceId::new("src"),
        Ok(vec![node("b", "src", &[])]),
    );
    assert!(cmds.is_empty());
    let review = state.review.expect("review opens");
    // Under the Ask policy `b` is read, but still waits for a decision.
    assert_eq!(review.counts().to_move, 1);
    assert_eq!(review.counts().pending, 1);
}

#[test]
fn a_failed_read_stops_the_setup_with_a_notice() {
    let mut state = state_on_a();
    choose(&mut state);
    let failure = crate::update::ObjectFailure {
        object: None,
        text: "HTTP 500".to_owned(),
    };
    let cmds = on_nodes_loaded(&mut state, SpaceId::new("src"), Err(failure));
    assert!(cmds.is_empty());
    assert!(state.move_load.is_none());
    assert!(state.review.is_none());
    assert!(state.notice.as_deref().unwrap_or("").contains("HTTP 500"));
}

#[test]
fn a_link_that_never_resolves_stops_instead_of_looping() {
    let mut state = state_on_a();
    choose(&mut state);
    on_nodes_loaded(
        &mut state,
        SpaceId::new("src"),
        Ok(vec![node("a", "src", &["ghost"])]),
    );
    // The read answered but without `ghost`: asking again would loop.
    let cmds = on_nodes_loaded(&mut state, SpaceId::new("src"), Ok(vec![]));
    assert!(cmds.is_empty());
    assert!(state.move_load.is_none());
    assert!(state.review.is_none());
    assert!(state
        .notice
        .as_deref()
        .unwrap_or("")
        .contains("could not be read"));
}

#[test]
fn a_mention_the_source_cannot_answer_is_checked_in_the_target_then_kept_as_a_reference() {
    let mut state = state_on_a();
    choose(&mut state);
    let src = SpaceId::new("src");
    let tgt = SpaceId::new("target");
    // The first read brings `a`, which mentions `b`; the link is recorded with it.
    mark_links(
        &mut state,
        &src,
        vec![(oid("a"), vec![(oid("b"), Via::Mention)])],
    );
    let cmds = on_nodes_loaded(&mut state, src.clone(), Ok(vec![node("a", "src", &["b"])]));
    assert_eq!(
        cmds,
        vec![Cmd::ReadMoveNodes {
            space: src.clone(),
            ids: vec![oid("b")],
        }]
    );
    // The source answers 404 for `b`, so it is read from the target next.
    let result = mark_missing(&mut state, &src, vec![oid("b")], vec![], Ok(vec![]));
    let cmds = on_nodes_loaded(&mut state, src, result);
    assert_eq!(
        cmds,
        vec![Cmd::ReadMoveNodes {
            space: tgt.clone(),
            ids: vec![oid("b")],
        }]
    );
    // The target does not hold `b` either: the mention keeps a Reference.
    let cmds = on_target_loaded(&mut state, tgt, vec![oid("b")], Ok(vec![]));
    assert!(cmds.is_empty(), "{cmds:?}");
    assert!(state.notice.is_none(), "{:?}", state.notice);
    let review = state.review.expect("review opens");
    assert_eq!(review.counts().references, 1);
    assert_eq!(review.counts().needs_fetch, 0);
    assert!(
        review
            .rows()
            .iter()
            .any(|row| row.id == oid("b") && row.decision == Some(Decision::Reference)),
        "the Reference is on screen"
    );
}

#[test]
fn a_mention_already_in_the_target_is_planned_there_without_a_row() {
    let mut state = state_on_a();
    choose(&mut state);
    let src = SpaceId::new("src");
    let tgt = SpaceId::new("target");
    mark_links(
        &mut state,
        &src,
        vec![(oid("a"), vec![(oid("b"), Via::Mention)])],
    );
    on_nodes_loaded(&mut state, src.clone(), Ok(vec![node("a", "src", &["b"])]));
    let result = mark_missing(&mut state, &src, vec![oid("b")], vec![], Ok(vec![]));
    on_nodes_loaded(&mut state, src, result);
    // The target holds `b`: it is in place, and nothing is asked about it.
    let cmds = on_target_loaded(
        &mut state,
        tgt.clone(),
        vec![],
        Ok(vec![node("b", "target", &[])]),
    );
    assert!(cmds.is_empty(), "{cmds:?}");
    let review = state.review.expect("review opens");
    assert_eq!(review.counts().pending, 0);
    assert_eq!(review.counts().references, 0);
    assert!(review.plan().already_in_target.contains(&oid("b")));
    // The target object is shown, greyed as information: it has no answer.
    let row = review
        .rows()
        .into_iter()
        .find(|row| row.id == oid("b"))
        .expect("the row is shown");
    assert!(row.in_target);
    assert_eq!(row.decision, None);
}

#[test]
fn a_body_link_missing_from_both_spaces_can_only_be_dropped() {
    let mut state = state_on_a();
    choose(&mut state);
    let src = SpaceId::new("src");
    let tgt = SpaceId::new("target");
    mark_links(
        &mut state,
        &src,
        vec![(
            oid("a"),
            vec![(oid("b"), Via::Mention), (oid("b"), Via::BodyLink)],
        )],
    );
    on_nodes_loaded(&mut state, src.clone(), Ok(vec![node("a", "src", &["b"])]));
    let result = mark_missing(&mut state, &src, vec![oid("b")], vec![], Ok(vec![]));
    on_nodes_loaded(&mut state, src, result);
    let cmds = on_target_loaded(&mut state, tgt, vec![oid("b")], Ok(vec![]));
    assert!(cmds.is_empty(), "{cmds:?}");
    assert!(state.move_load.is_none());
    assert!(state.notice.is_none(), "{:?}", state.notice);
    let mut review = state.review.expect("review opens");
    assert_eq!(review.counts().dropped, 1);
    let row = review
        .rows()
        .into_iter()
        .find(|row| row.id == oid("b"))
        .expect("the row is shown");
    assert_eq!(row.decision, Some(Decision::Drop));
    assert_eq!(row.suggested, None);
    assert!(!row.may_move);
    assert!(!row.may_reference);
    assert!(review.decide(oid("b"), Decision::Move).is_err());
    assert!(review.decide(oid("b"), Decision::Reference).is_err());
}

#[test]
fn a_missing_link_that_is_not_a_mention_still_stops_the_setup() {
    let mut state = state_on_a();
    choose(&mut state);
    let src = SpaceId::new("src");
    let name = state.name_of(&oid("b"));
    let result = mark_missing(
        &mut state,
        &src,
        vec![oid("b")],
        vec![],
        Ok(vec![node("a", "src", &["b"])]),
    );
    let cmds = on_nodes_loaded(&mut state, src, result);
    assert!(cmds.is_empty());
    assert!(state.review.is_none());
    assert!(state.move_load.is_none());
    let notice = state.notice.as_deref().unwrap_or("");
    assert!(notice.contains("could not be read"), "{notice}");
    assert!(notice.contains(&name), "the object is named: {notice}");
}

#[test]
fn a_mention_to_an_object_deleted_for_good_is_dropped_without_a_question() {
    let mut state = state_on_a();
    choose(&mut state);
    let src = SpaceId::new("src");
    mark_links(
        &mut state,
        &src,
        vec![(oid("a"), vec![(oid("b"), Via::Mention)])],
    );
    on_nodes_loaded(&mut state, src.clone(), Ok(vec![node("a", "src", &["b"])]));
    // The source answers 410 for `b`: it was deleted for good, so no space holds it.
    let result = mark_missing(&mut state, &src, vec![], vec![oid("b")], Ok(vec![]));
    let cmds = on_nodes_loaded(&mut state, src, result);
    assert!(cmds.is_empty(), "{cmds:?}");
    assert!(state.move_load.is_none());
    assert!(state.notice.is_none(), "{:?}", state.notice);
    let review = state.review.expect("review opens");
    assert_eq!(review.counts().dropped, 1);
    let row = row_of(&review, "b");
    assert_eq!(row.decision, Some(Decision::Drop));
    assert!(!row.may_move);
    assert!(!row.may_reference);
}

#[test]
fn a_gone_object_that_no_link_names_still_stops_the_setup() {
    let mut state = state_on_a();
    choose(&mut state);
    let src = SpaceId::new("src");
    let result = mark_missing(
        &mut state,
        &src,
        vec![],
        vec![oid("b")],
        Ok(vec![node("a", "src", &["b"])]),
    );
    let cmds = on_nodes_loaded(&mut state, src, result);
    assert!(cmds.is_empty());
    assert!(state.review.is_none());
    assert!(state.move_load.is_none());
    assert!(state
        .notice
        .as_deref()
        .unwrap_or("")
        .contains("could not be read"));
}

#[test]
fn replies_for_another_space_are_ignored() {
    let mut state = state_on_a();
    choose(&mut state);
    let cmds = on_nodes_loaded(&mut state, SpaceId::new("elsewhere"), Ok(vec![]));
    assert!(cmds.is_empty());
    assert!(state.move_load.is_some());
    assert!(state.review.is_none());
}

/// A load with `a` (the root) that links to the template `t` in `src`.
fn load_with_template(state: &mut AppState) -> MoveLoad {
    let mut template = node("t", "src", &[]);
    template.type_key = "template".to_owned();
    let mut graph = Graph::new();
    graph.insert(node("a", "src", &["t"]));
    graph.insert(template);
    let load = MoveLoad {
        source: SpaceId::new("src"),
        target: SpaceId::new("target"),
        roots: vec![oid("a")],
        graph,
        asked: BTreeSet::new(),
        decisions: Decisions::new(),
        unreadable: BTreeSet::new(),
        checks: BTreeSet::new(),
        templates_asked: BTreeSet::new(),
        reuse: BTreeMap::new(),
    };
    state.move_load = None;
    load
}

fn row_of(review: &Review, id: &str) -> crate::review::Row {
    review
        .rows()
        .into_iter()
        .find(|row| row.id == oid(id))
        .expect("the row is listed")
}

#[test]
pub(super) fn the_template_is_asked_about_once_before_the_review_opens() {
    let mut state = state_on_a();
    let load = load_with_template(&mut state);
    let cmds = advance(&mut state, load);
    assert!(
        matches!(&cmds[..], [Cmd::MatchTemplates { ids, .. }] if ids == &[oid("t")]),
        "{cmds:?}"
    );
    assert!(state.review.is_none(), "the review waits for the answer");
}

#[test]
pub(super) fn an_identical_template_is_reused_without_a_question_or_a_row() {
    let mut state = state_on_a();
    let mut load = load_with_template(&mut state);
    load.templates_asked.insert(oid("t"));
    state.move_load = Some(load.clone());
    let cmds = on_templates_matched(
        &mut state,
        SpaceId::new("src"),
        SpaceId::new("target"),
        Ok(vec![(oid("t"), oid("twin"))]),
    );
    assert!(
        !cmds
            .iter()
            .any(|cmd| matches!(cmd, Cmd::MatchTemplates { .. })),
        "{cmds:?}"
    );
    let review = state.review.as_ref().expect("the review opens");
    assert_eq!(review.plan().reused.get(&oid("t")), Some(&oid("twin")));
    assert!(
        review.rows().iter().all(|row| row.id != oid("t")),
        "a reused template has no row"
    );
    assert_eq!(review.counts().pending, 0, "no template is left to decide");
}

#[test]
pub(super) fn a_template_without_an_identical_twin_stays_undecided() {
    let mut state = state_on_a();
    let mut load = load_with_template(&mut state);
    load.templates_asked.insert(oid("t"));
    state.move_load = Some(load);
    on_templates_matched(
        &mut state,
        SpaceId::new("src"),
        SpaceId::new("target"),
        Ok(vec![]),
    );
    let review = state.review.as_ref().expect("the review opens");
    assert_eq!(row_of(review, "t").decision, None);
    assert_eq!(review.counts().pending, 1);
}

#[test]
pub(super) fn a_failed_template_check_leaves_the_template_undecided_with_a_notice() {
    let mut state = state_on_a();
    let mut load = load_with_template(&mut state);
    load.templates_asked.insert(oid("t"));
    state.move_load = Some(load);
    on_templates_matched(
        &mut state,
        SpaceId::new("src"),
        SpaceId::new("target"),
        Err(crate::update::ObjectFailure {
            object: Some(oid("t")),
            text: "the target did not answer".to_owned(),
        }),
    );
    assert!(state
        .notice
        .as_deref()
        .unwrap_or("")
        .contains("could not compare"));
    let review = state.review.as_ref().expect("the review opens");
    assert_eq!(row_of(review, "t").decision, None);
}
