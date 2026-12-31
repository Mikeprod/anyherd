use super::*;

use anyherd_core::{ObjectId, SpaceId};

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::state::{AppState, Load, Pane};

#[test]
pub(super) fn key_release_events_are_ignored() {
    let mut state = AppState::new();
    let release = KeyEvent::new_with_kind(
        KeyCode::Char('q'),
        KeyModifiers::NONE,
        KeyEventKind::Release,
    );
    update(&mut state, Msg::Key(release));
    assert!(!state.quit);
}

#[test]
pub(super) fn a_key_press_clears_the_move_log_and_backup_rows() {
    let mut state = AppState::new();
    state.move_log = Some("/logs/run.jsonl".to_owned());
    state.move_backup = Some("/backups/run.jsonl".to_owned());
    update(&mut state, press(KeyCode::Char('j')));
    assert_eq!(state.move_log, None);
    assert_eq!(state.move_backup, None);
}

#[test]
pub(super) fn plain_q_does_not_quit_and_says_ctrl_q_does() {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('q')));
    assert!(!state.quit, "q must not quit");
    assert_eq!(state.warning.as_deref(), Some(QUIT_HINT));
    assert_eq!(state.notice, None, "the hint is a warning, not an error");
}

#[test]
pub(super) fn q_typed_in_the_filter_bar_is_text_not_a_hint() {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('/')));
    update(&mut state, press(KeyCode::Char('q')));
    assert_eq!(state.filter_draft.as_deref(), Some("q"));
    assert_eq!(state.warning, None);
    assert!(!state.quit);
}

#[test]
pub(super) fn ctrl_q_quits_and_ctrl_c_does_not() {
    let mut state = AppState::new();
    update(
        &mut state,
        Msg::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL)),
    );
    assert!(state.quit);

    let mut state = AppState::new();
    update(
        &mut state,
        Msg::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
    );
    assert!(!state.quit, "ctrl+c does not quit");
}

/// Ctrl+Q only quits from the main list. Inside a modal it is ignored, so it cannot end
/// the session by accident (ADR-0029).
#[test]
pub(super) fn ctrl_q_does_not_quit_inside_a_modal() {
    let ctrl_q = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL);

    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('?')));
    update(&mut state, Msg::Key(ctrl_q));
    assert!(!state.quit, "ctrl+q must not quit from the help overlay");

    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('/')));
    update(&mut state, Msg::Key(ctrl_q));
    assert!(!state.quit, "ctrl+q must not quit from the filter bar");
    assert_eq!(
        state.filter_draft.as_deref(),
        Some(""),
        "ctrl+q must not type a q into the filter bar"
    );
}

#[test]
pub(super) fn question_mark_toggles_help_and_blocks_other_keys() {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('?')));
    assert!(state.help_open);

    update(&mut state, press(KeyCode::Char('q')));
    assert!(!state.quit, "q must not quit while help is open");

    update(&mut state, press(KeyCode::Esc));
    assert!(!state.help_open);
}

#[test]
pub(super) fn tab_moves_focus_between_spaces_objects_and_preview() {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Tab));
    assert_eq!(state.focus, Pane::Objects);
    update(&mut state, press(KeyCode::Tab));
    assert_eq!(state.focus, Pane::Preview);
    update(&mut state, press(KeyCode::BackTab));
    assert_eq!(state.focus, Pane::Objects);
}

#[test]
pub(super) fn t_focuses_the_types_pane_from_any_pane() {
    let mut state = AppState::new();
    state.focus = Pane::Preview;
    update(&mut state, press(KeyCode::Char('t')));
    assert_eq!(state.focus, Pane::Types);
}

#[test]
pub(super) fn movement_in_preview_does_nothing() {
    let mut state = with_spaces();
    state.focus = Pane::Preview;
    let cmds = update(&mut state, press(KeyCode::Char('j')));
    assert!(cmds.is_empty());
    assert_eq!(state.selected_space, 0);
}

#[test]
pub(super) fn space_in_spaces_or_preview_does_nothing() {
    let mut state = with_objects();
    for pane in [Pane::Spaces, Pane::Preview] {
        state.focus = pane;
        let cmds = update(&mut state, press(KeyCode::Char(' ')));
        assert!(cmds.is_empty());
        assert!(state.selected.is_empty(), "space selects only in Objects");
        assert_eq!(state.type_filter, None);
    }
}

#[test]
pub(super) fn moving_in_types_changes_selection_without_a_request() {
    let mut state = with_types();
    let cmds = update(&mut state, press(KeyCode::Char('j')));
    assert!(cmds.is_empty());
    assert_eq!(state.selected_type, 2, "row 2 is the second type, `note`");
    assert_eq!(state.type_filter, None, "moving does not filter");
}

#[test]
pub(super) fn moving_in_spaces_loads_the_new_space() {
    let mut state = with_spaces();
    let cmds = update(&mut state, press(KeyCode::Char('j')));
    assert_eq!(
        cmds,
        vec![
            Cmd::LoadTypes(SpaceId::new("s2")),
            objects_of("s2", None, state.objects_generation)
        ]
    );
    assert_eq!(state.selected_space, 1);
    assert_eq!(state.objects, Load::Loading);
}

#[test]
pub(super) fn moving_past_the_last_space_does_nothing() {
    let mut state = with_spaces();
    update(&mut state, press(KeyCode::Char('j')));
    let cmds = update(&mut state, press(KeyCode::Char('j')));
    assert!(cmds.is_empty());
    assert_eq!(state.selected_space, 1);
}

#[test]
pub(super) fn space_in_types_does_not_select_the_first_object() {
    let mut state = with_types();
    update(&mut state, press(KeyCode::Char(' ')));
    assert!(state.selected.is_empty());
}

#[test]
pub(super) fn moving_stops_at_the_last_visible_object() {
    let mut state = with_objects();
    apply_filter(&mut state, "name:road");
    let cmds = update(&mut state, press(KeyCode::Char('j')));
    assert!(cmds.is_empty());
    assert_eq!(state.selected_object, 0);
}

#[test]
pub(super) fn enter_in_the_review_opens_the_step_zero_approval() {
    use crate::review::Review;
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

    let mut graph = Graph::new();
    graph.insert(Node {
        id: ObjectId::new("a"),
        space: SpaceId::new("src"),
        name: "a".into(),
        type_key: "task".into(),
        refs: vec![],
    });
    let request = Request {
        roots: vec![ObjectId::new("a")],
        target: SpaceId::new("dst"),
    };
    let mut state = AppState::new();
    state.review = Some(Review::open(graph, request, MissingPolicy::Ask).unwrap());

    let cmds = update(&mut state, press(KeyCode::Enter));

    assert_eq!(
        cmds,
        vec![Cmd::LoadSchema {
            source: SpaceId::new("src"),
            target: SpaceId::new("dst"),
            type_keys: vec!["task".into()],
        }]
    );
    assert!(state.schema.is_some());
}

/// With Caps Lock on, `T` arrives without Shift. The list says so instead of doing nothing.
#[test]
pub(super) fn caps_lock_on_a_list_key_shows_the_hint() {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('T')));
    assert_eq!(state.warning.as_deref(), Some(CAPS_LOCK_HINT));
    assert!(!state.quit);
}

/// Shifted `L` still opens the log, so it is not hinted.
#[test]
pub(super) fn shifted_capital_l_is_not_a_caps_lock_hint() {
    let mut state = AppState::new();
    let shifted = KeyEvent::new(KeyCode::Char('L'), KeyModifiers::SHIFT);
    update(&mut state, Msg::Key(shifted));
    assert_ne!(state.warning.as_deref(), Some(CAPS_LOCK_HINT));
}

/// Caps Lock turns Ctrl+Q into Ctrl+`Q`: it must still quit.
#[test]
pub(super) fn ctrl_q_quits_with_caps_lock_on() {
    let mut state = AppState::new();
    let ctrl_q = KeyEvent::new(KeyCode::Char('Q'), KeyModifiers::CONTROL);
    update(&mut state, Msg::Key(ctrl_q));
    assert!(state.quit, "ctrl+Q quits");
}

#[test]
pub(super) fn i_switches_the_ids_view_on_and_off() {
    let mut state = AppState::new();
    assert!(!state.show_ids, "off at start");
    update(&mut state, press(KeyCode::Char('i')));
    assert!(state.show_ids);
    update(&mut state, press(KeyCode::Char('i')));
    assert!(!state.show_ids);
}

#[test]
pub(super) fn switching_the_ids_view_shows_the_top_of_the_preview() {
    let mut state = AppState::new();
    state.preview_scroll = 7;
    update(&mut state, press(KeyCode::Char('i')));
    assert_eq!(state.preview_scroll, 0);
}
