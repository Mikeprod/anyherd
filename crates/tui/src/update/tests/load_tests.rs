use super::*;

use anyherd_core::{ObjectId, SpaceId};

use crossterm::event::KeyCode;

use crate::state::{AppState, Detail, Load, Pane, Related};

#[test]
pub(super) fn init_requests_spaces() {
    let mut state = AppState::new();
    let cmds = update(&mut state, Msg::Init);
    assert_eq!(cmds, vec![Cmd::LoadSpaces]);
    assert_eq!(state.spaces, Load::Loading);
}

#[test]
pub(super) fn spaces_loaded_selects_first_and_loads_its_objects() {
    let state = with_spaces();
    assert_eq!(state.selected_space, 0);
    assert_eq!(state.objects, Load::Loading);
}

#[test]
pub(super) fn spaces_loaded_emits_types_then_objects_for_first_space() {
    let mut state = AppState::new();
    update(&mut state, Msg::Init);
    let cmds = update(&mut state, Msg::SpacesLoaded(Ok(vec![space("s1", "Work")])));
    assert_eq!(
        cmds,
        vec![
            Cmd::LoadTypes(SpaceId::new("s1")),
            objects_of("s1", None, 1),
            Cmd::LoadAccess(vec![SpaceId::new("s1")])
        ]
    );
}

#[test]
pub(super) fn stale_types_reply_is_ignored() {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::TypesLoaded {
            space: SpaceId::new("s2"),
            result: Ok(vec![object_type("note")]),
        },
    );
    assert_eq!(state.types, Load::Loading);
}

#[test]
pub(super) fn types_loaded_for_active_space_are_shown() {
    let state = with_types();
    assert_eq!(state.selected_type().map(|t| t.key.as_str()), Some("task"));
}

#[test]
pub(super) fn stale_objects_reply_is_ignored() {
    let mut state = with_spaces();
    let cmds = update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s2"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o9", "s2", "Old")])),
        },
    );
    assert!(cmds.is_empty());
    assert_eq!(state.objects, Load::Loading);
}

#[test]
pub(super) fn objects_loaded_waits_before_the_detail_of_first_object() {
    let mut state = with_spaces();
    let cmds = update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o1", "s1", "Task")])),
        },
    );
    assert_eq!(
        cmds,
        vec![Cmd::DelayDetail {
            request: state.detail_request,
            delay: crate::update::detail::DETAIL_DELAY,
        }]
    );
    assert_eq!(state.detail, Load::Loading);
}

#[test]
pub(super) fn detail_loads_once_the_highlight_has_rested() {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o1", "s1", "Task")])),
        },
    );
    let request = state.detail_request;
    let cmds = update(&mut state, Msg::DetailDue { request });
    assert_eq!(
        cmds,
        vec![Cmd::LoadDetail {
            space: SpaceId::new("s1"),
            id: ObjectId::new("o1"),
            others: vec![],
        }]
    );
}

#[test]
pub(super) fn only_the_object_the_highlight_stops_on_loads_its_detail() {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![
                object("o1", "s1", "Task"),
                object("o2", "s1", "Task"),
                object("o3", "s1", "Task"),
            ])),
        },
    );
    state.focus = Pane::Objects;
    let mut waits = Vec::new();
    for _ in 0..2 {
        waits.push(state.detail_request);
        update(&mut state, press(KeyCode::Down));
    }
    waits.push(state.detail_request);
    for request in &waits[..2] {
        let cmds = update(&mut state, Msg::DetailDue { request: *request });
        assert!(cmds.is_empty(), "a moved-on highlight does not load");
    }
    let cmds = update(&mut state, Msg::DetailDue { request: waits[2] });
    assert_eq!(
        cmds,
        vec![Cmd::LoadDetail {
            space: SpaceId::new("s1"),
            id: ObjectId::new("o3"),
            others: vec![],
        }]
    );
}

#[test]
pub(super) fn stale_detail_reply_is_ignored() {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o1", "s1", "Task")])),
        },
    );
    update(
        &mut state,
        Msg::DetailLoaded {
            id: ObjectId::new("o-other"),
            result: Ok(Detail::default()),
        },
    );
    assert_eq!(state.detail, Load::Loading);
}

#[test]
pub(super) fn detail_reply_for_selected_object_is_shown() {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o1", "s1", "Task")])),
        },
    );
    update(
        &mut state,
        Msg::DetailLoaded {
            id: ObjectId::new("o1"),
            result: Ok(Detail {
                done: false,
                links: vec![Related {
                    id: ObjectId::new("o2"),
                    name: "Task two".into(),
                }],
                backlinks: vec![Related {
                    id: ObjectId::new("o3"),
                    name: "Project Alpha".into(),
                }],
                description: Some("Write the spike".into()),
                body: "Read the API notes.".into(),
                ..Detail::default()
            }),
        },
    );
    assert_eq!(
        state.detail,
        Load::Ready(Detail {
            done: false,
            links: vec![Related {
                id: ObjectId::new("o2"),
                name: "Task two".into(),
            }],
            backlinks: vec![Related {
                id: ObjectId::new("o3"),
                name: "Project Alpha".into(),
            }],
            description: Some("Write the spike".into()),
            body: "Read the API notes.".into(),
            ..Detail::default()
        })
    );
}

#[test]
pub(super) fn spaces_error_sets_failed_state_and_notice() {
    let mut state = AppState::new();
    update(&mut state, Msg::Init);
    update(&mut state, Msg::SpacesLoaded(Err("unauthorized".into())));
    assert_eq!(state.spaces, Load::Failed("unauthorized".into()));
    assert_eq!(state.notice.as_deref(), Some("unauthorized"));
}

#[test]
pub(super) fn unavailable_detail_for_another_object_is_ignored() {
    let mut state = with_objects();
    update(
        &mut state,
        Msg::DetailUnavailable {
            id: ObjectId::new("o2"),
            reason: "server error".into(),
        },
    );
    assert_eq!(state.detail, Load::Loading);
}

#[test]
pub(super) fn a_server_that_cannot_render_the_object_shows_no_preview() {
    let mut state = with_objects();
    update(
        &mut state,
        Msg::DetailUnavailable {
            id: ObjectId::new("o1"),
            reason: "API returned 500: server error".into(),
        },
    );
    assert_eq!(
        state.detail,
        Load::Unavailable("API returned 500: server error".into())
    );
}

#[test]
pub(super) fn r_reloads_spaces() {
    let mut state = with_spaces();
    let cmds = update(&mut state, press(KeyCode::Char('r')));
    assert_eq!(cmds, vec![Cmd::LoadSpaces]);
    assert_eq!(state.spaces, Load::Loading);
}

#[test]
pub(super) fn a_notice_survives_a_successful_load() {
    let mut state = with_types();
    state.type_filter = None;
    state.notice = Some("could not save".to_owned());
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o1", "s1", "Named")])),
        },
    );
    assert_eq!(state.notice.as_deref(), Some("could not save"));
}

#[test]
pub(super) fn the_next_key_press_clears_a_notice() {
    let mut state = with_types();
    state.notice = Some("could not save".to_owned());
    update(&mut state, press(KeyCode::Down));
    assert_eq!(state.notice, None);
}

#[test]
pub(super) fn the_same_key_that_fails_again_shows_the_notice_again() {
    let mut state = with_types();
    state.selected_type = 0;
    state.focus = Pane::Types;
    update(&mut state, press(KeyCode::Char(' ')));
    assert!(state.filter.shows_bin());
    update(&mut state, press(KeyCode::Char('m')));
    assert_eq!(state.notice.as_deref(), Some(BIN_MOVE_REFUSED));
    update(&mut state, press(KeyCode::Char('x')));
    assert_eq!(state.notice, None, "any key clears it");
    update(&mut state, press(KeyCode::Char('m')));
    assert_eq!(state.notice.as_deref(), Some(BIN_MOVE_REFUSED));
}

fn in_the_bin() -> AppState {
    let mut state = with_types();
    state.selected_type = 0;
    state.focus = Pane::Types;
    update(&mut state, press(KeyCode::Char(' ')));
    state
}

#[test]
pub(super) fn r_in_the_bin_asks_first_and_reloads_on_a_second_r() {
    let mut state = in_the_bin();
    let cmds = update(&mut state, press(KeyCode::Char('r')));
    assert!(cmds.is_empty(), "the first r only shows the hint");
    assert_eq!(state.warning.as_deref(), Some(BIN_RELOAD_HINT));
    assert_eq!(state.notice, None, "the hint is a warning, not an error");
    let cmds = update(&mut state, press(KeyCode::Char('r')));
    assert_eq!(cmds, vec![Cmd::LoadSpaces]);
    assert_eq!(state.notice, None);
}

#[test]
pub(super) fn another_key_cancels_the_reload_request() {
    let mut state = in_the_bin();
    update(&mut state, press(KeyCode::Char('r')));
    update(&mut state, press(KeyCode::Char('j')));
    let cmds = update(&mut state, press(KeyCode::Char('r')));
    assert!(cmds.is_empty(), "r after another key asks again");
    assert_eq!(state.warning.as_deref(), Some(BIN_RELOAD_HINT));
}

#[test]
pub(super) fn edit_in_the_bin_says_editing_is_not_allowed_and_what_is() {
    let mut state = with_types();
    state.selected_type = 0;
    state.focus = Pane::Types;
    update(&mut state, press(KeyCode::Char(' ')));
    update(&mut state, press(KeyCode::Char('e')));
    let notice = state.notice.clone().expect("a notice explains the refusal");
    assert!(
        notice.contains("Editing is not allowed in the Bin"),
        "{notice}"
    );
    assert!(
        notice.contains("only [R] restore and [D] delete"),
        "{notice}"
    );
    assert!(!notice.contains("leave it"), "{notice}");
}

#[test]
pub(super) fn move_in_the_bin_says_moving_is_not_allowed_and_what_is() {
    let mut state = in_the_bin();
    update(&mut state, press(KeyCode::Char('m')));
    let notice = state.notice.clone().expect("a notice explains the refusal");
    assert!(
        notice.contains("Moving is not allowed in the Bin"),
        "{notice}"
    );
    assert!(
        notice.contains("only [R] restore and [D] delete"),
        "{notice}"
    );
    assert!(!notice.contains("leave it"), "{notice}");
}

#[test]
pub(super) fn move_and_edit_in_the_bin_each_name_their_own_action() {
    let mut state = with_types();
    state.selected_type = 0;
    state.focus = Pane::Types;
    update(&mut state, press(KeyCode::Char(' ')));
    update(&mut state, press(KeyCode::Char('e')));
    assert_eq!(state.notice.as_deref(), Some(BIN_EDIT_REFUSED));
    update(&mut state, press(KeyCode::Char('g')));
    assert_eq!(state.notice.as_deref(), Some(BIN_EDIT_REFUSED));
    update(&mut state, press(KeyCode::Char('m')));
    assert_eq!(state.notice.as_deref(), Some(BIN_MOVE_REFUSED));
}
