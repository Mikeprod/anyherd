use super::*;

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::{AppState, BulkStage};

use crate::update::Cmd;

use anyterm_core::ObjectId;

/// The notice for a write that stopped part way. It names the object the write failed
/// on, by its name, never by its id.
fn stopped_notice(
    state: &AppState,
    key: &str,
    written: usize,
    total: usize,
    failed_on: Option<&ObjectId>,
    error: &str,
) -> String {
    let at = failed_on
        .map(|id| format!(", at {}", state.name_of(id)))
        .unwrap_or_default();
    format!("write of {key} stopped after {written} of {total} objects{at}: {error}")
}

pub(super) fn preview_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    match key.code {
        KeyCode::Esc => {
            state.bulk = None;
            vec![]
        }
        KeyCode::Backspace => {
            if let Some(typed) = preview_typed(state) {
                typed.pop();
            }
            vec![]
        }
        KeyCode::Char(ch) if ch.is_ascii_digit() => {
            if let Some(typed) = preview_typed(state) {
                typed.push(ch);
            }
            vec![]
        }
        KeyCode::Enter => confirm(state),
        _ => vec![],
    }
}

/// Enter at the preview: writes only when the typed count equals the number of writes.
pub(super) fn confirm(state: &mut AppState) -> Vec<Cmd> {
    let Some(BulkStage::Preview { plan, typed, .. }) = stage(state).cloned() else {
        return vec![];
    };
    let writes = plan.writes();
    if typed.parse::<usize>().ok() != Some(writes.len()) {
        let error = format!("type {} and press enter to write", writes.len());
        set_preview_error(state, error);
        return vec![];
    }
    let Some(space) = state.active_space().map(|space| space.id.clone()) else {
        return vec![];
    };
    set_stage(
        state,
        BulkStage::Writing {
            key: plan.key.clone(),
            total: writes.len(),
        },
    );
    vec![Cmd::WriteProperty {
        space,
        key: plan.key,
        value: plan.value,
        ids: writes,
    }]
}

/// The writes finished, or stopped at the first failure. Either way the edit closes.
pub fn on_written(
    state: &mut AppState,
    key: String,
    total: usize,
    written: usize,
    error: Option<String>,
    failed_on: Option<ObjectId>,
    warnings: Vec<String>,
) {
    if !matches!(stage(state), Some(BulkStage::Writing { .. })) {
        return;
    }
    state.bulk = None;
    match error {
        Some(error) => {
            state.notice = Some(stopped_notice(
                state,
                &key,
                written,
                total,
                failed_on.as_ref(),
                &error,
            ));
        }
        None => {
            let mut info = format!("set {key} on {}", objects_word(total));
            if let Some(first) = warnings.first() {
                info.push_str(&format!(" ({} warning(s), first: {first})", warnings.len()));
            }
            state.info = Some(info);
        }
    }
}
