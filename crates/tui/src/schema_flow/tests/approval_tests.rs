use super::*;

use anyherd_core::schema::SchemaError;

use anyherd_core::{ObjectId, SpaceId};

use crossterm::event::KeyCode;

use crate::review::Review;

use crate::update::Cmd;

use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

#[test]
pub(super) fn enter_in_the_review_asks_for_the_types_of_the_moved_objects() {
    let mut state = state_with_review();
    let cmds = open(&mut state);
    assert_eq!(
        cmds,
        vec![Cmd::LoadSchema {
            source: SpaceId::new("src"),
            target: SpaceId::new("dst"),
            type_keys: vec!["task".into()],
        }]
    );
    assert_eq!(state.schema.as_ref().unwrap().stage, Stage::Loading);
}

#[test]
pub(super) fn enter_is_refused_while_a_row_is_undecided() {
    let mut state = state_with_review();
    state.review = Some({
        let mut graph = Graph::new();
        graph.insert(Node {
            id: ObjectId::new("a"),
            space: SpaceId::new("src"),
            name: "a".into(),
            type_key: "task".into(),
            refs: vec![ObjectId::new("b")],
        });
        graph.insert(Node {
            id: ObjectId::new("b"),
            space: SpaceId::new("src"),
            name: "b".into(),
            type_key: "note".into(),
            refs: vec![],
        });
        let request = Request {
            roots: vec![ObjectId::new("a")],
            target: SpaceId::new("dst"),
        };
        Review::open(graph, request, MissingPolicy::Ask).unwrap()
    });
    assert!(open(&mut state).is_empty());
    assert!(state.schema.is_none());
    assert!(state.notice.is_some());
}

#[test]
pub(super) fn loaded_plans_show_on_screen() {
    let mut state = state_with_review();
    open(&mut state);
    on_loaded(
        &mut state,
        SpaceId::new("dst"),
        vec![plan_of("task", vec![create_type("task")])],
    );
    assert!(matches!(
        state.schema.as_ref().unwrap().stage,
        Stage::Ready { .. }
    ));
}

#[test]
pub(super) fn a_reply_for_another_target_is_ignored() {
    let mut state = state_with_review();
    open(&mut state);
    on_loaded(&mut state, SpaceId::new("elsewhere"), vec![]);
    assert_eq!(state.schema.as_ref().unwrap().stage, Stage::Loading);
}

#[test]
pub(super) fn loaded_plans_with_nothing_to_create_skip_the_approval() {
    let mut state = state_with_review();
    open(&mut state);
    let cmds = on_loaded(
        &mut state,
        SpaceId::new("dst"),
        vec![plan_of("task", vec![])],
    );
    assert!(state.schema.is_none(), "the approval must not open");
    assert!(matches!(cmds.as_slice(), [Cmd::FindDuplicates { .. }]));
    assert!(state.review.is_some());
    assert!(state.copy.is_some());
    assert!(state.info.is_none(), "no status when nothing is created");
}

#[test]
pub(super) fn loaded_plans_with_a_creation_still_open_the_approval() {
    let mut state = state_with_review();
    open(&mut state);
    let cmds = on_loaded(
        &mut state,
        SpaceId::new("dst"),
        vec![plan_of("task", vec![create_type("task")])],
    );
    assert!(cmds.is_empty());
    assert!(matches!(
        state.schema.as_ref().unwrap().stage,
        Stage::Ready { .. }
    ));
    assert!(state.copy.is_none());
}

#[test]
pub(super) fn ctrl_q_does_not_type_into_the_approval() {
    let mut state = ready(vec![plan_of("task", vec![create_type("task")])]);
    let ctrl_q = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL);
    on_key(&mut state, ctrl_q);
    let Stage::Ready { typed, .. } = &state.schema.as_ref().unwrap().stage else {
        panic!("the approval should still be ready");
    };
    assert!(typed.is_empty(), "typed: {typed:?}");
}

#[test]
pub(super) fn nothing_to_create_goes_on_to_the_copy() {
    let mut state = ready(vec![plan_of("task", vec![])]);
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert!(matches!(cmds.as_slice(), [Cmd::FindDuplicates { .. }]));
    assert!(state.schema.is_none());
    assert!(state.review.is_some());
    assert!(state.copy.is_some());
    assert!(state.info.is_none(), "no status when nothing is created");
}

#[test]
pub(super) fn esc_closes_the_approval_and_keeps_the_review() {
    let mut state = ready(vec![plan_of("task", vec![create_type("task")])]);
    on_key(&mut state, press(KeyCode::Esc));
    assert!(state.schema.is_none());
    assert!(state.review.is_some());
}

#[test]
pub(super) fn success_goes_on_to_the_copy() {
    let mut state = ready(vec![plan_of("task", vec![create_type("task")])]);
    type_text(&mut state, "task");
    on_key(&mut state, press(KeyCode::Enter));
    on_applied(&mut state, SpaceId::new("dst"), 1, Ok(()));
    assert!(state.schema.is_none());
    assert!(state.review.is_some());
    assert!(state.copy.is_some());
    assert!(state.info.as_deref().unwrap().contains("created 1"));
}

#[test]
pub(super) fn failure_closes_the_move_and_says_to_plan_again() {
    let mut state = ready(vec![plan_of("task", vec![create_type("task")])]);
    type_text(&mut state, "task");
    on_key(&mut state, press(KeyCode::Enter));
    on_applied(&mut state, SpaceId::new("dst"), 1, Err("HTTP 400".into()));
    assert!(state.review.is_none());
    assert!(state.notice.as_deref().unwrap().contains("HTTP 400"));
}

#[test]
pub(super) fn keys_do_nothing_while_creations_are_in_flight() {
    let mut state = ready(vec![plan_of("task", vec![create_type("task")])]);
    type_text(&mut state, "task");
    on_key(&mut state, press(KeyCode::Enter));
    on_key(&mut state, press(KeyCode::Esc));
    assert!(state.schema.is_some());
}

#[test]
pub(super) fn refusals_have_a_sentence() {
    let text = describe_refusal(&SchemaError::Unsupported {
        key: "status".into(),
        format: "select".into(),
    });
    assert!(text.contains("status"));
    assert!(text.contains("options"));
}
