use super::*;

use std::collections::BTreeSet;

use anyterm_core::ObjectId;

use crate::state::AppState;

/// Keeps only the selected objects that are still visible.
pub(super) fn prune_selection(state: &mut AppState) {
    let visible: BTreeSet<ObjectId> = state
        .visible_objects()
        .iter()
        .map(|object| object.id.clone())
        .collect();
    state.selected.retain(|id| visible.contains(id));
}

pub(super) fn toggle_selection(state: &mut AppState) -> Vec<Cmd> {
    if let Some(id) = state.selected_object().map(|object| object.id.clone()) {
        if !state.selected.remove(&id) {
            state.selected.insert(id);
        }
    }
    vec![]
}

pub(super) fn select_all_visible(state: &mut AppState) -> Vec<Cmd> {
    // Selecting now would take only the objects listed so far.
    if state.objects_next.is_some() {
        state.notice =
            Some("the objects are still loading: select all once they are listed".into());
        return vec![];
    }
    let ids: Vec<ObjectId> = state
        .visible_objects()
        .iter()
        .map(|object| object.id.clone())
        .collect();
    state.selected.extend(ids);
    vec![]
}

pub(super) fn clear_selection(state: &mut AppState) -> Vec<Cmd> {
    state.selected.clear();
    vec![]
}
