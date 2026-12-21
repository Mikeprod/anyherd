use super::*;

use std::time::Duration;

use anyterm_core::{ObjectId, SpaceId};

use crate::state::{AppState, Detail, Load};

/// The labels read for a space. Ignored unless the space is still the active one.
pub(super) fn on_labels_loaded(
    state: &mut AppState,
    space: SpaceId,
    labels: Vec<(ObjectId, String)>,
) -> Vec<Cmd> {
    if state.active_space().map(|active| &active.id) == Some(&space) {
        state.labels.extend(labels);
    }
    vec![]
}

/// How long the highlight must rest on an object before its preview loads. Holding
/// `j` passes many objects; only the one it stops on is loaded.
pub(crate) const DETAIL_DELAY: Duration = Duration::from_millis(300);

/// Starts the wait before the preview of the selected object loads. Any earlier wait
/// is cancelled by the new request number.
pub(super) fn select_object(state: &mut AppState) -> Vec<Cmd> {
    state.preview_scroll = 0;
    state.detail_request += 1;
    let has_object = state.active_space().is_some() && state.selected_object().is_some();
    if !has_object {
        state.detail = Load::Idle;
        return vec![];
    }
    state.detail = Load::Loading;
    vec![Cmd::DelayDetail {
        request: state.detail_request,
        delay: DETAIL_DELAY,
    }]
}

/// The rest period is over. The preview loads only if no other selection came since.
pub(super) fn on_detail_due(state: &mut AppState, request: u64) -> Vec<Cmd> {
    if request != state.detail_request {
        return vec![];
    }
    let space = state.active_space().map(|space| space.id.clone());
    let object = state.selected_object().map(|object| object.id.clone());
    match (space, object) {
        (Some(space), Some(id)) => vec![Cmd::LoadDetail {
            others: state.probe_spaces(&space),
            space,
            id,
        }],
        _ => vec![],
    }
}

pub(super) fn on_detail_loaded(
    state: &mut AppState,
    id: ObjectId,
    result: Result<Detail, String>,
) -> Vec<Cmd> {
    if state.selected_object().map(|object| &object.id) != Some(&id) {
        return vec![];
    }
    state.detail = match result {
        Ok(value) => Load::Ready(value),
        Err(error) => Load::Failed(error),
    };
    vec![]
}

pub(super) fn on_detail_unavailable(
    state: &mut AppState,
    id: ObjectId,
    reason: String,
) -> Vec<Cmd> {
    if state.selected_object().map(|object| &object.id) == Some(&id) {
        state.detail = Load::Unavailable(reason);
    }
    vec![]
}
