//! Switching profile (`p`). This module is pure: the picker only records a request
//! in `AppState::profile_request`, and the runtime performs the switch
//! (`runtime/switch.rs`). A switch to a prod profile waits for its name to be typed.

use anyherd_core::access::Permission;
use crossterm::event::{KeyCode, KeyEvent};

use crate::state::{AppState, ProfileInfo, ProfilePicker};
use crate::update::{reload, Cmd};

#[cfg(test)]
mod tests;

/// Opens the picker on the active profile. With one profile there is nothing to pick.
pub fn open(state: &mut AppState) {
    if state.profiles.len() < 2 {
        state.notice = Some(
            "only one profile is configured (default). Add one in a terminal with `anyherd profile add <NAME> --url <URL>`, then restart anyherd"
                .to_owned(),
        );
        return;
    }
    state.profile_picker = Some(ProfilePicker {
        cursor: state.active_profile,
        confirm: None,
    });
}

pub fn on_key(state: &mut AppState, key: KeyEvent) {
    let Some(picker) = state.profile_picker.clone() else {
        return;
    };
    match picker.confirm {
        Some(typed) => on_confirm_key(state, picker.cursor, typed, key.code),
        None => on_list_key(state, picker.cursor, key.code),
    }
}

fn on_list_key(state: &mut AppState, cursor: usize, code: KeyCode) {
    let last = state.profiles.len().saturating_sub(1);
    match code {
        KeyCode::Esc => state.profile_picker = None,
        // The profiles are one row in the status bar, so left and right move along it.
        KeyCode::Char('l') | KeyCode::Right => set_cursor(state, (cursor + 1).min(last)),
        KeyCode::Char('h') | KeyCode::Left => set_cursor(state, cursor.saturating_sub(1)),
        KeyCode::Enter => choose(state, cursor),
        _ => {}
    }
}

/// Typing the name of a prod profile. Enter switches only when the name matches exactly.
fn on_confirm_key(state: &mut AppState, cursor: usize, typed: String, code: KeyCode) {
    let Some(profile) = state.profiles.get(cursor).cloned() else {
        state.profile_picker = None;
        return;
    };
    let mut typed = typed;
    match code {
        KeyCode::Esc => set_confirm(state, None),
        KeyCode::Backspace => {
            typed.pop();
            set_confirm(state, Some(typed));
        }
        KeyCode::Char(c) => {
            typed.push(c);
            set_confirm(state, Some(typed));
        }
        KeyCode::Enter if typed == profile.name => request(state, cursor),
        KeyCode::Enter => {
            state.notice = Some(format!(
                "type {} exactly to switch, or esc to go back",
                profile.name
            ));
        }
        _ => {}
    }
}

fn set_cursor(state: &mut AppState, cursor: usize) {
    if let Some(picker) = state.profile_picker.as_mut() {
        picker.cursor = cursor;
    }
}

fn set_confirm(state: &mut AppState, confirm: Option<String>) {
    if let Some(picker) = state.profile_picker.as_mut() {
        picker.confirm = confirm;
    }
}

/// Enter on a row of the list: the active profile closes the picker, an unusable one
/// says why, a prod one asks for its name, and any other is switched to at once.
fn choose(state: &mut AppState, cursor: usize) {
    let Some(profile) = state.profiles.get(cursor).cloned() else {
        return;
    };
    if cursor == state.active_profile {
        state.profile_picker = None;
        return;
    }
    if !profile.usable {
        state.notice = Some(format!(
            "no saved API key for profile {}. Run `anyherd --profile {} auth` first.",
            profile.name, profile.name
        ));
        return;
    }
    if profile.prod {
        set_confirm(state, Some(String::new()));
        state.warning = Some(format!(
            "{} is a prod profile. Type its name and press enter to switch, or esc to go back.",
            profile.name
        ));
        return;
    }
    request(state, cursor);
}

fn request(state: &mut AppState, cursor: usize) {
    state.profile_picker = None;
    state.profile_request = Some(cursor);
}

/// The picker's rows as text, for the status line: the active profile has `*`, the
/// highlighted one has `[ ]`, and one without a key has `(no key)`.
pub fn picker_text(state: &AppState, picker: &ProfilePicker) -> String {
    state
        .profiles
        .iter()
        .enumerate()
        .map(|(index, profile)| row_text(profile, index, state.active_profile, picker.cursor))
        .collect::<Vec<_>>()
        .join("  ")
}

fn row_text(profile: &ProfileInfo, index: usize, active: usize, cursor: usize) -> String {
    let mark = if index == active { "*" } else { "" };
    let name = if index == cursor {
        format!("[{}]", profile.name)
    } else {
        profile.name.clone()
    };
    let prod = if profile.prod { " PROD" } else { "" };
    let key = if profile.usable { "" } else { " (no key)" };
    let access = match profile.permission {
        Permission::Unknown => String::new(),
        known => format!(" ({})", known.label()),
    };
    format!("{mark}{name}{prod}{key}{access}")
}

/// Called when the runtime has switched the backend. The old profile's screen is
/// dropped as a whole, so no list, selection, plan or preview of it survives.
pub fn on_switched(state: &mut AppState, index: usize) -> Vec<Cmd> {
    let profiles = std::mem::take(&mut state.profiles);
    let screen = state.screen;
    let name = profiles
        .get(index)
        .map_or_else(String::new, |profile| profile.name.clone());
    let mut fresh = AppState::new();
    fresh.profiles = profiles;
    fresh.active_profile = index;
    fresh.screen = screen;
    fresh.info = Some(format!("switched to profile {name}"));
    *state = fresh;
    reload(state)
}
