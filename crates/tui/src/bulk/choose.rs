use super::*;

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::{AppState, BulkEdit, BulkStage};

use crate::update::Cmd;

/// Keys while an edit is open. Replies arrive as `Msg`s, so only keys are handled here.
pub fn on_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    match stage(state) {
        Some(BulkStage::Choosing { .. }) => choose_key(state, key),
        Some(BulkStage::Value { .. }) => value_key(state, key),
        Some(BulkStage::Preview { .. }) => preview_key(state, key),
        Some(BulkStage::Loading | BulkStage::Reading { .. }) => {
            if key.code == KeyCode::Esc {
                state.bulk = None;
            }
            vec![]
        }
        Some(BulkStage::Writing { .. }) | None => vec![],
    }
}

pub(super) fn choose_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    match key.code {
        KeyCode::Esc => {
            state.bulk = None;
            vec![]
        }
        KeyCode::Down | KeyCode::Char('j') => {
            move_cursor(state, 1);
            vec![]
        }
        KeyCode::Up | KeyCode::Char('k') => {
            move_cursor(state, -1);
            vec![]
        }
        KeyCode::Enter => choose(state),
        _ => vec![],
    }
}

/// Enter on a row: a property moves on to its value, the toggle shows or hides the rest.
pub(super) fn choose(state: &mut AppState) -> Vec<Cmd> {
    let rows = rows_now(state);
    match rows.get(cursor_now(state)) {
        Some(Row::Pick(property)) => {
            let property = property.clone();
            set_stage(
                state,
                BulkStage::Value {
                    property,
                    draft: String::new(),
                    error: None,
                },
            );
        }
        Some(Row::Off(property)) => {
            let message = format!(
                "{} is not a property of this type, so it cannot be set here",
                property.name
            );
            set_message(state, Some(message));
        }
        Some(Row::Toggle { expanded }) => {
            let expanded = !*expanded;
            set_expanded(state, expanded);
        }
        None => {}
    }
    vec![]
}

/// Sets `expanded` and puts the cursor on the toggle, which moves when rows appear.
pub(super) fn set_expanded(state: &mut AppState, expanded: bool) {
    if let Some(BulkEdit {
        stage:
            BulkStage::Choosing {
                expanded: shown,
                message,
                ..
            },
        ..
    }) = state.bulk.as_mut()
    {
        *shown = expanded;
        *message = None;
    }
    let last = rows_now(state).len().saturating_sub(1);
    set_cursor(state, last);
}

pub(super) fn move_cursor(state: &mut AppState, delta: isize) {
    set_message(state, None);
    let len = rows_now(state).len();
    if len == 0 {
        return;
    }
    let target = (cursor_now(state) as isize + delta).clamp(0, len as isize - 1);
    set_cursor(state, target as usize);
}
