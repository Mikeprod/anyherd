use super::*;

use anyterm_core::{ObjectId, SpaceId};

use anyterm_move::Report;

use crossterm::event::KeyCode;

use crate::state::{AppState, Load};

use crate::update::Cmd;

use anyterm_core::plan::{Graph, MissingPolicy, Node, Request};

use crate::review::Review;

#[test]
pub(super) fn opening_asks_the_target_and_shows_checking_until_it_answers() {
    let mut state = AppState::new();
    let mut graph = Graph::new();
    graph.insert(Node {
        id: ObjectId::new("a"),
        space: SpaceId::new("src"),
        name: "a".into(),
        type_key: "task".into(),
        refs: vec![],
    });
    state.review = Some(
        Review::open(
            graph,
            Request {
                roots: vec![ObjectId::new("a")],
                target: SpaceId::new("dst"),
            },
            MissingPolicy::Ask,
        )
        .unwrap(),
    );
    let cmds = open(&mut state, &[]);
    assert!(matches!(cmds[0], Cmd::FindDuplicates { .. }));
    assert_eq!(state.copy.as_ref().unwrap().stage, CopyStage::Checking);
    on_key(&mut state, press(KeyCode::Char('1')));
    assert_eq!(state.copy.as_ref().unwrap().stage, CopyStage::Checking);
}

#[test]
pub(super) fn opening_shows_the_copy_ready_with_nothing_typed() {
    let state = state_with_review();
    let screen = state.copy.as_ref().unwrap();
    assert_eq!(screen.plan.to_move, vec![ObjectId::new("a")]);
    assert_eq!(
        screen.stage,
        CopyStage::Ready {
            typed: String::new(),
            error: None,
            duplicates: vec![],
            confirmed: false,
            compare: false,
        }
    );
}

#[test]
pub(super) fn the_screen_names_the_spaces_and_falls_back_to_their_ids() {
    let mut state = state_with_review();
    assert_eq!(state.copy.as_ref().unwrap().source_name, "src");
    state.spaces = Load::Ready(vec![
        anyterm_core::Space {
            id: SpaceId::new("src"),
            name: "Work".into(),
        },
        anyterm_core::Space {
            id: SpaceId::new("dst"),
            name: "Tech".into(),
        },
    ]);
    state.review = None;
    state.copy = None;
    let mut graph = Graph::new();
    graph.insert(Node {
        id: ObjectId::new("a"),
        space: SpaceId::new("src"),
        name: "a".into(),
        type_key: "task".into(),
        refs: vec![],
    });
    state.review = Some(
        Review::open(
            graph,
            Request {
                roots: vec![ObjectId::new("a")],
                target: SpaceId::new("dst"),
            },
            MissingPolicy::Ask,
        )
        .unwrap(),
    );
    open(&mut state, &[]);
    let screen = state.copy.as_ref().unwrap();
    assert_eq!(
        (screen.source_name.as_str(), screen.target_name.as_str()),
        ("Work", "Tech")
    );
}

#[test]
pub(super) fn a_wrong_count_is_refused_and_nothing_runs() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "2");
    assert!(on_key(&mut state, press(KeyCode::Enter)).is_empty());
    let CopyStage::Ready { error, .. } = &state.copy.as_ref().unwrap().stage else {
        panic!("still ready");
    };
    assert!(error.as_deref().unwrap().contains("Type 1"));
}

#[test]
pub(super) fn enter_does_nothing_until_move_or_copy_is_chosen() {
    let mut state = state_with_review();
    type_text(&mut state, "1");
    assert!(on_key(&mut state, press(KeyCode::Enter)).is_empty());
    let error = match &state.copy.as_ref().unwrap().stage {
        CopyStage::Ready { error, .. } => error.clone(),
        other => panic!("expected the ready stage, got {other:?}"),
    };
    assert!(error.unwrap().contains("Press m"));
}

#[test]
pub(super) fn move_starts_the_run_with_delete_set() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('m')));
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::RunCopy { action, .. } = &cmds[0] else {
        panic!("expected the run");
    };
    assert_eq!(
        *action,
        anyterm_move::SourceAction::Bin,
        "m moves: the originals are archived after verify"
    );
}

#[test]
pub(super) fn move_for_good_starts_the_run_with_permanent_delete() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('P')));
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::RunCopy { action, .. } = &cmds[0] else {
        panic!("expected the run");
    };
    assert_eq!(
        *action,
        anyterm_move::SourceAction::Permanent,
        "P moves and deletes the originals for good"
    );
}

#[test]
pub(super) fn p_alone_is_not_enough_without_the_count() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('P')));
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty(), "Enter needs the typed count, even after P");
}

/// The copy's messages name the objects from the review, so no id is shown for a moved
/// object (ADR-0024).
#[test]
pub(super) fn the_copy_screen_carries_the_names_its_run_will_use() {
    let state = state_with_review();
    let screen = state.copy.as_ref().unwrap();
    assert_eq!(
        screen.names.get(&ObjectId::new("a")).map(String::as_str),
        Some("a"),
        "{:?}",
        screen.names
    );
}

#[test]
pub(super) fn a_wrong_count_names_the_chosen_action() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('P')));
    type_text(&mut state, "7");
    on_key(&mut state, press(KeyCode::Enter));
    let CopyStage::Ready { error, .. } = &state.copy.as_ref().unwrap().stage else {
        panic!("the screen is still ready for the count");
    };
    let error = error.as_deref().unwrap();
    assert!(error.contains("to move for good"), "{error}");
}

#[test]
pub(super) fn the_right_count_starts_the_run_once() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::RunCopy {
        source,
        target,
        plan,
        roots,
        confirmed,
        defaults: _,
        action,
        names: _,
    } = &cmds[0]
    else {
        panic!("expected the run");
    };
    assert_eq!(
        *action,
        anyterm_move::SourceAction::Keep,
        "k copies: the originals stay"
    );
    assert_eq!(source, &SpaceId::new("src"));
    assert_eq!(target, &SpaceId::new("dst"));
    assert_eq!(plan.to_move, vec![ObjectId::new("a")]);
    assert_eq!(roots, &vec![ObjectId::new("a")]);
    assert!(confirmed.is_empty());
    assert_eq!(state.copy.as_ref().unwrap().stage, CopyStage::Running);
    assert!(on_key(&mut state, press(KeyCode::Enter)).is_empty());
}

#[test]
pub(super) fn a_duplicate_blocks_the_run_until_c_confirms_it() {
    let mut state = state_checked(vec![duplicate_of("a", "a")]);
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    assert!(on_key(&mut state, press(KeyCode::Enter)).is_empty());
    let CopyStage::Ready { error, .. } = &state.copy.as_ref().unwrap().stage else {
        panic!("still ready");
    };
    assert!(error.as_deref().unwrap().contains("Press c"));

    on_key(&mut state, press(KeyCode::Char('c')));
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::RunCopy { confirmed, .. } = &cmds[0] else {
        panic!("expected the run once confirmed");
    };
    assert_eq!(confirmed, &vec![ObjectId::new("a")]);
}

#[test]
pub(super) fn v_shows_and_hides_the_comparison_only_with_duplicates() {
    let mut state = state_checked(vec![duplicate_of("a", "a")]);
    on_key(&mut state, press(KeyCode::Char('v')));
    assert!(matches!(
        state.copy.as_ref().unwrap().stage,
        CopyStage::Ready { compare: true, .. }
    ));
    on_key(&mut state, press(KeyCode::Char('v')));
    assert!(matches!(
        state.copy.as_ref().unwrap().stage,
        CopyStage::Ready { compare: false, .. }
    ));

    let mut plain = state_with_review();
    on_key(&mut plain, press(KeyCode::Char('v')));
    assert!(matches!(
        plain.copy.as_ref().unwrap().stage,
        CopyStage::Ready { compare: false, .. }
    ));
}

#[test]
pub(super) fn h_holds_the_duplicates_out_and_checks_again() {
    let mut state = state_checked(vec![duplicate_of("a", "a")]);
    let cmds = on_key(&mut state, press(KeyCode::Char('h')));
    assert!(cmds.is_empty(), "nothing is left to check");
    assert!(
        state.copy.is_none(),
        "the only object is held out, so nothing is copied"
    );
    assert!(state.info.as_deref().unwrap().contains("nothing to copy"));
}

#[test]
pub(super) fn a_failed_check_closes_the_copy_and_copies_nothing() {
    let mut state = state_with_review();
    state.copy = None;
    state.review = None;
    state.notice = None;
    let mut graph = Graph::new();
    graph.insert(Node {
        id: ObjectId::new("a"),
        space: SpaceId::new("src"),
        name: "a".into(),
        type_key: "task".into(),
        refs: vec![],
    });
    state.review = Some(
        Review::open(
            graph,
            Request {
                roots: vec![ObjectId::new("a")],
                target: SpaceId::new("dst"),
            },
            MissingPolicy::Ask,
        )
        .unwrap(),
    );
    open(&mut state, &[]);
    on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Err(crate::update::ObjectFailure {
            object: None,
            text: "HTTP 500".into(),
        }),
    );
    assert!(state.copy.is_none());
    assert!(state
        .notice
        .as_deref()
        .unwrap()
        .contains("Nothing was copied"));
}

#[test]
pub(super) fn esc_closes_before_the_run_and_is_ignored_during_it() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    on_key(&mut state, press(KeyCode::Enter));
    on_key(&mut state, press(KeyCode::Esc));
    assert!(state.copy.is_some(), "esc does not stop a run in flight");

    let mut closed = state_with_review();
    on_key(&mut closed, press(KeyCode::Esc));
    assert!(closed.copy.is_none());
    assert!(closed.review.is_some(), "esc keeps the review");
}

#[test]
pub(super) fn success_closes_the_move_and_shows_the_counts_and_log() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    on_key(&mut state, press(KeyCode::Enter));
    let report = Report {
        backup: None,
        copied: 1,
        reused: 0,
        adopted: 0,
        links_rewritten: 0,
        links_dropped: 0,
        copies: Default::default(),
        deleted: Vec::new(),
        kept: Vec::new(),
    };
    on_finished(
        &mut state,
        SpaceId::new("dst"),
        "/log.jsonl".into(),
        Ok(report),
    );
    assert!(state.copy.is_none());
    assert!(state.review.is_none());
    assert!(state.info.as_deref().unwrap().contains("copied 1"));
    assert_eq!(state.move_log.as_deref(), Some("/log.jsonl"));
}

#[test]
pub(super) fn failure_closes_the_move_and_says_nothing_was_deleted() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    on_key(&mut state, press(KeyCode::Enter));
    on_finished(
        &mut state,
        SpaceId::new("dst"),
        "/log.jsonl".into(),
        Err("HTTP 500".into()),
    );
    assert!(state.review.is_none());
    let notice = state.notice.as_deref().unwrap();
    assert!(notice.contains("HTTP 500") && notice.contains("Nothing was deleted"));
}

#[test]
pub(super) fn digits_are_refused_until_an_action_is_chosen() {
    fn typed(state: &AppState) -> String {
        match &state.copy.as_ref().unwrap().stage {
            CopyStage::Ready { typed, .. } => typed.clone(),
            other => panic!("expected the count prompt, got {other:?}"),
        }
    }
    let mut state = state_checked(vec![]);
    on_key(&mut state, press(KeyCode::Char('1')));
    assert_eq!(typed(&state), "", "no digit before the action");
    let error = match &state.copy.as_ref().unwrap().stage {
        CopyStage::Ready { error, .. } => error.clone().unwrap_or_default(),
        _ => String::new(),
    };
    assert!(error.contains("Press m, k or P first"), "{error}");

    on_key(&mut state, press(KeyCode::Char('k')));
    on_key(&mut state, press(KeyCode::Char('1')));
    assert_eq!(typed(&state), "1", "the count is typed after the action");
}
