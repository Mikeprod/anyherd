use super::*;

use anyherd_core::{parse_filter, Filter, ObjectId, ObjectType};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::state::{AppState, Load, Pane};

/// Space in the Types pane: writes `type=<key>` into the bar, so the objects are
/// listed by that type. On the type that is already the whole filter, it clears the bar.
pub(super) fn filter_by_selected_type(state: &mut AppState) -> Vec<Cmd> {
    if state.focus != Pane::Types {
        return vec![];
    }
    // Row 0 is the Bin: `archived` in the bar, toggled the same way as a type.
    if state.selected_type == 0 {
        let text = if state.filter.shows_bin() {
            ""
        } else {
            "archived"
        };
        return apply_filter(state, text);
    }
    let Some(object_type) = state.selected_type().cloned() else {
        return vec![];
    };
    let text = format!("type={}", object_type.key);
    if state.filter_text == text {
        apply_filter(state, "")
    } else {
        apply_filter(state, &text)
    }
}

/// `F` from any pane: clears the bar and shows every object of the space.
pub(super) fn clear_filter(state: &mut AppState) -> Vec<Cmd> {
    apply_filter(state, "")
}

pub(super) fn start_filter_edit(state: &mut AppState) -> Vec<Cmd> {
    state.filter_draft = Some(state.filter_text.clone());
    state.filter_error = None;
    vec![]
}

/// Keys while the bar is open. Enter applies, Esc discards, everything else edits.
pub(super) fn on_filter_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    match key.code {
        KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            state.filter_draft.get_or_insert_with(String::new).push(ch);
            vec![]
        }
        KeyCode::Backspace => {
            if let Some(draft) = state.filter_draft.as_mut() {
                draft.pop();
            }
            vec![]
        }
        KeyCode::Enter => {
            let text = state.filter_draft.clone().unwrap_or_default();
            apply_filter(state, &text)
        }
        KeyCode::Esc => {
            state.filter_draft = None;
            state.filter_error = None;
            vec![]
        }
        _ => vec![],
    }
}

/// Applies `text` as the filter. A filter that does not parse, or that the
/// backend cannot evaluate, is rejected: the bar stays open with the error.
pub(super) fn apply_filter(state: &mut AppState, text: &str) -> Vec<Cmd> {
    let previous = state.selected_object().map(|object| object.id.clone());
    let (filter, type_filter) = match resolve_filter(text, state) {
        Ok(resolved) => resolved,
        Err(error) => {
            state.filter_error = Some(error);
            return vec![];
        }
    };
    let type_changed = type_filter != state.type_filter;
    // The Bin is a different list from the space's objects, so entering or leaving it reloads.
    let bin_changed = filter.shows_bin() != state.filter.shows_bin();
    state.filter = filter;
    state.filter_text = text.to_owned();
    state.filter_draft = None;
    state.filter_error = None;
    state.type_filter = type_filter;
    if type_changed || bin_changed {
        state.selected.clear();
        state.selected_object = 0;
        state.detail = Load::Idle;
        state.preview_scroll = 0;
        return load_objects(state);
    }
    local_filter_changed(state, previous)
}

/// Parses `text` and resolves its type term against the loaded types.
pub(super) fn resolve_filter(
    text: &str,
    state: &AppState,
) -> Result<(Filter, Option<ObjectType>), String> {
    let filter = parse_filter(text).map_err(|error| error.to_string())?;
    filter
        .check_supported()
        .map_err(|error| error.to_string())?;
    if !filter.has_type_term() {
        return Ok((filter, None));
    }
    let Some(types) = state.types.ready() else {
        return Err("types are not loaded yet; try again in a moment".to_owned());
    };
    let key = filter.type_key(types).map_err(|error| error.to_string())?;
    let object_type = key.and_then(|key| types.iter().find(|t| t.key == key).cloned());
    Ok((filter, object_type))
}

/// After a local-only change: drops hidden selections, keeps the highlight in
/// range, and loads the detail only when the highlighted object changed.
pub(super) fn local_filter_changed(state: &mut AppState, previous: Option<ObjectId>) -> Vec<Cmd> {
    prune_selection(state);
    let len = state.visible_objects().len();
    state.selected_object = state.selected_object.min(len.saturating_sub(1));
    if state.selected_object().map(|object| object.id.clone()) == previous {
        return vec![];
    }
    select_object(state)
}

pub(super) fn clear_bar(state: &mut AppState) {
    state.filter = Filter::default();
    state.filter_text.clear();
    state.filter_draft = None;
    state.filter_error = None;
    state.selected.clear();
}
