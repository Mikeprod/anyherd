use super::*;

use crate::state::ProfileInfo;
use anyherd_core::SpaceId;

fn profile(name: &str, prod: bool, usable: bool) -> ProfileInfo {
    ProfileInfo {
        name: name.to_owned(),
        prod,
        usable,
        permission: anyherd_core::access::Permission::Unknown,
    }
}

/// `default` (active), `test`, and `prod`, the prod one with a key.
fn state_with_profiles() -> AppState {
    let mut state = AppState::new();
    state.profiles = vec![
        profile("default", false, true),
        profile("test", false, true),
        profile("prod", true, true),
    ];
    state
}

fn press(state: &mut AppState, code: KeyCode) {
    on_key(state, KeyEvent::from(code));
}

fn cursor(state: &AppState) -> usize {
    state.profile_picker.as_ref().unwrap().cursor
}

#[test]
fn with_one_profile_the_picker_says_why_it_does_not_open() {
    let mut state = AppState::new();
    state.profiles = vec![profile("default", false, true)];
    open(&mut state);
    assert!(state.profile_picker.is_none());
    let notice = state.notice.unwrap();
    assert!(notice.contains("(default)"), "{notice}");
    assert!(notice.contains("anyherd profile add"), "{notice}");
}

#[test]
fn the_picker_opens_on_the_active_profile_and_moves_within_the_list() {
    let mut state = state_with_profiles();
    state.active_profile = 1;
    open(&mut state);
    assert_eq!(cursor(&state), 1);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Right);
    assert_eq!(cursor(&state), 2, "the cursor stops at the last row");
    press(&mut state, KeyCode::Left);
    assert_eq!(cursor(&state), 1);
}

#[test]
fn the_picker_also_moves_with_h_and_l_and_ignores_up_and_down() {
    let mut state = state_with_profiles();
    open(&mut state);
    press(&mut state, KeyCode::Char('l'));
    assert_eq!(cursor(&state), 1);
    press(&mut state, KeyCode::Char('h'));
    assert_eq!(cursor(&state), 0);
    press(&mut state, KeyCode::Down);
    press(&mut state, KeyCode::Up);
    press(&mut state, KeyCode::Char('j'));
    press(&mut state, KeyCode::Char('k'));
    assert_eq!(
        cursor(&state),
        0,
        "vertical keys do nothing in a horizontal list"
    );
}

#[test]
fn enter_on_the_active_profile_only_closes_the_picker() {
    let mut state = state_with_profiles();
    open(&mut state);
    press(&mut state, KeyCode::Enter);
    assert!(state.profile_picker.is_none());
    assert!(state.profile_request.is_none());
}

#[test]
fn a_usable_profile_is_switched_to_at_once() {
    let mut state = state_with_profiles();
    open(&mut state);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Enter);
    assert_eq!(state.profile_request, Some(1));
    assert!(state.profile_picker.is_none());
}

#[test]
fn a_profile_without_a_key_is_refused_with_the_command_to_pair_it() {
    let mut state = state_with_profiles();
    state.profiles[1].usable = false;
    open(&mut state);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Enter);
    assert!(state.profile_request.is_none());
    let notice = state.notice.unwrap();
    assert!(notice.contains("anyherd --profile test auth"), "{notice}");
    assert!(state.profile_picker.is_some(), "the picker stays open");
}

#[test]
fn a_prod_profile_needs_its_name_typed_before_the_switch() {
    let mut state = state_with_profiles();
    open(&mut state);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Enter);
    assert!(state.profile_request.is_none(), "no switch before the name");
    assert_eq!(
        state.profile_picker.as_ref().unwrap().confirm,
        Some(String::new())
    );

    press(&mut state, KeyCode::Char('p'));
    press(&mut state, KeyCode::Char('r'));
    press(&mut state, KeyCode::Enter);
    assert!(
        state.profile_request.is_none(),
        "a partial name does not switch"
    );
    assert!(state.notice.is_some());

    press(&mut state, KeyCode::Backspace);
    press(&mut state, KeyCode::Backspace);
    for c in "prod".chars() {
        press(&mut state, KeyCode::Char(c));
    }
    press(&mut state, KeyCode::Enter);
    assert_eq!(state.profile_request, Some(2));
}

#[test]
fn esc_during_the_name_goes_back_to_the_list_and_does_not_switch() {
    let mut state = state_with_profiles();
    open(&mut state);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Right);
    press(&mut state, KeyCode::Enter);
    press(&mut state, KeyCode::Esc);
    assert!(state.profile_picker.as_ref().unwrap().confirm.is_none());
    press(&mut state, KeyCode::Esc);
    assert!(state.profile_picker.is_none());
    assert!(state.profile_request.is_none());
}

#[test]
fn a_switch_drops_the_old_profile_screen_and_reloads_spaces() {
    let mut state = state_with_profiles();
    state.selected.insert(anyherd_core::ObjectId::new("o1"));
    state.opened.insert(SpaceId::new("s1"));
    state.review = None;
    state.objects = crate::state::Load::Ready(Vec::new());
    state.spaces = crate::state::Load::Ready(Vec::new());
    state.screen = ratatui::layout::Rect::new(0, 0, 100, 30);

    let cmds = on_switched(&mut state, 1);

    assert_eq!(cmds, vec![Cmd::LoadSpaces]);
    assert_eq!(state.active_profile, 1);
    assert_eq!(state.profiles.len(), 3, "the profile list is kept");
    assert!(state.selected.is_empty());
    assert!(state.opened.is_empty());
    assert_eq!(state.objects, crate::state::Load::Idle);
    assert_eq!(state.screen.width, 100, "the terminal size is kept");
    assert!(state.info.unwrap().contains("test"));
}

#[test]
fn the_picker_text_marks_the_active_and_the_highlighted_rows() {
    let mut state = state_with_profiles();
    state.profiles[2].usable = false;
    let picker = ProfilePicker {
        cursor: 1,
        confirm: None,
    };
    assert_eq!(
        picker_text(&state, &picker),
        "*default  [test]  prod PROD (no key)"
    );
}
