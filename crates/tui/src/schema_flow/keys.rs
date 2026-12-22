use super::*;

use anyherd_core::schema::order_steps;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::flow::open_copy_without_creations;

use crate::state::AppState;

use crate::update::Cmd;

/// Keys while the approval is open. It is modal: every key is handled here.
pub fn on_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    let Some(screen) = state.schema.as_mut() else {
        return vec![];
    };
    match &mut screen.stage {
        Stage::Loading => {
            if key.code == KeyCode::Esc {
                state.schema = None;
            }
            vec![]
        }
        Stage::Applying { .. } => vec![],
        Stage::Ready { .. } => on_ready_key(state, key),
    }
}

pub(super) fn on_ready_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    match key.code {
        KeyCode::Esc => {
            state.schema = None;
            vec![]
        }
        KeyCode::Backspace => {
            if let Some(typed) = typed_mut(state) {
                typed.pop();
            }
            set_error(state, None);
            vec![]
        }
        KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            if let Some(typed) = typed_mut(state) {
                if typed.chars().count() < 64 {
                    typed.push(ch);
                }
            }
            set_error(state, None);
            vec![]
        }
        KeyCode::Enter => confirm(state),
        _ => vec![],
    }
}

/// Enter: closes when nothing needs creating, and otherwise approves the next
/// creation when its key was typed. The last key starts the creations. Objects of
/// a type that cannot be created are held out of the copy.
pub(super) fn confirm(state: &mut AppState) -> Vec<Cmd> {
    let Some(screen) = state.schema.as_ref() else {
        return vec![];
    };
    let Stage::Ready {
        types,
        typed,
        approved,
        ..
    } = &screen.stage
    else {
        return vec![];
    };
    let target = screen.target.clone();
    let typed = typed.clone();
    let approved = *approved;
    let names = creation_names(types);
    let steps = order_steps(ok_steps(types));
    let held = state
        .review
        .as_ref()
        .map(|review| held_objects(review, types))
        .unwrap_or_default();
    if names.is_empty() {
        return open_copy_without_creations(state, &held);
    }
    let Some(expected) = names.get(approved).cloned() else {
        return vec![];
    };
    if typed != expected {
        let message = format!(
            "you typed {typed:?}. Type {expected} and press Enter ({approved} of {} approved)",
            names.len()
        );
        set_error(state, Some(message));
        return vec![];
    }
    let done = approved + 1;
    if done < names.len() {
        if let Some(screen) = state.schema.as_mut() {
            if let Stage::Ready {
                typed,
                approved,
                error,
                ..
            } = &mut screen.stage
            {
                *approved = done;
                typed.clear();
                *error = None;
            }
        }
        return vec![];
    }
    if let Some(screen) = state.schema.as_mut() {
        screen.stage = Stage::Applying {
            total: names.len(),
            held,
        };
    }
    vec![Cmd::ApplySchema { target, steps }]
}

pub(super) fn typed_mut(state: &mut AppState) -> Option<&mut String> {
    match &mut state.schema.as_mut()?.stage {
        Stage::Ready { typed, .. } => Some(typed),
        _ => None,
    }
}

pub(super) fn set_error(state: &mut AppState, message: Option<String>) {
    if let Some(screen) = state.schema.as_mut() {
        if let Stage::Ready { error, .. } = &mut screen.stage {
            *error = message;
        }
    }
}
