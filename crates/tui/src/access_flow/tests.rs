use super::*;
use crate::state::{Load, ProfileInfo};
use crate::update::{update, Cmd, Msg};
use anyherd_core::{ObjectId, ObjectSummary, Space};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn press(state: &mut AppState, code: KeyCode) -> Vec<Cmd> {
    update(state, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)))
}

fn space(id: &str, name: &str) -> Space {
    Space {
        id: SpaceId::new(id),
        name: name.into(),
    }
}

fn access(entries: &[(&str, Permission)]) -> LoadedAccess {
    LoadedAccess {
        key: entries[0].1,
        spaces: entries
            .iter()
            .map(|(id, permission)| {
                let access = SpaceAccess {
                    permission: *permission,
                    role: None,
                };
                (SpaceId::new(*id), access)
            })
            .collect(),
    }
}

/// s1 is active with one selected object. s2 is the other space.
fn state_with(first: Permission, second: Permission) -> AppState {
    let mut state = AppState::new();
    state.spaces = Load::Ready(vec![space("s1", "Work"), space("s2", "Home")]);
    state.objects = Load::Ready(vec![ObjectSummary {
        id: ObjectId::new("o1"),
        space: SpaceId::new("s1"),
        name: "Plan".into(),
        type_key: "task".into(),
        template_for: None,
        template_default: false,
    }]);
    state.selected.insert(ObjectId::new("o1"));
    let loaded = access(&[("s1", first), ("s2", second)]);
    update(&mut state, Msg::AccessLoaded(loaded));
    state
}

#[test]
fn edit_and_move_are_refused_on_a_read_only_space() {
    for key in ['e', 'g', 'm'] {
        let mut state = state_with(Permission::Read, Permission::ReadWrite);
        assert!(press(&mut state, KeyCode::Char(key)).is_empty());
        assert!(state.bulk.is_none() && state.move_target.is_none(), "{key}");
        let notice = state.notice.unwrap_or_default();
        assert!(notice.contains("can only read Work"), "{key}: {notice}");
    }
}

#[test]
fn a_writable_or_unknown_space_is_not_refused() {
    for permission in [Permission::ReadWrite, Permission::Unknown] {
        let mut state = state_with(permission, permission);
        press(&mut state, KeyCode::Char('g'));
        assert!(state.bulk.is_some());
        let mut state = state_with(permission, permission);
        press(&mut state, KeyCode::Char('m'));
        assert!(state.move_target.is_some());
    }
}

#[test]
fn a_read_only_target_is_refused_and_the_picker_stays_open() {
    let mut state = state_with(Permission::ReadWrite, Permission::Read);
    press(&mut state, KeyCode::Char('m'));
    assert!(press(&mut state, KeyCode::Enter).is_empty());
    assert!(state.move_target.is_some() && state.move_load.is_none());
    assert!(state.notice.unwrap_or_default().contains("Home"));
}

#[test]
fn bin_actions_are_refused_on_a_read_only_space() {
    for key in ['R', 'D'] {
        let mut state = state_with(Permission::Read, Permission::ReadWrite);
        state.focus = crate::state::Pane::Types;
        press(&mut state, KeyCode::Char(' '));
        assert!(state.filter.shows_bin());
        update(
            &mut state,
            Msg::Key(KeyEvent::new(KeyCode::Char(key), KeyModifiers::SHIFT)),
        );
        assert!(state.bin.is_none(), "{key}");
        assert!(state.notice.unwrap_or_default().contains("can only read"));
    }
}

#[test]
fn a_profile_switch_drops_the_access_and_reads_it_again() {
    let profile = |name: &str| ProfileInfo {
        name: name.into(),
        prod: false,
        usable: true,
        permission: Permission::Unknown,
    };
    let mut state = state_with(Permission::Read, Permission::Read);
    state.profiles = vec![profile("a"), profile("b")];
    update(&mut state, Msg::ProfileSwitched(1));
    assert!(state.access.is_empty());
    let cmds = update(&mut state, Msg::SpacesLoaded(Ok(vec![space("s1", "Work")])));
    assert!(cmds.contains(&Cmd::LoadAccess(vec![SpaceId::new("s1")])));
    update(
        &mut state,
        Msg::AccessLoaded(access(&[("s1", Permission::ReadWrite)])),
    );
    assert!(!is_read_only(&state, &SpaceId::new("s1")));
    assert_eq!(state.profiles[0].permission, Permission::Unknown);
    assert_eq!(state.profiles[1].permission, Permission::ReadWrite);
}
