use super::*;

use anyterm_core::{ObjectId, Property, SpaceId};

use crate::state::{AppState, BulkEdit, BulkStage};

/// The key of the property under the cursor, when the picker is open on a property.
#[cfg(test)]
pub fn highlighted_key(state: &AppState) -> Option<String> {
    match rows_now(state).get(cursor_now(state))? {
        Row::Pick(property) => Some(property.key.clone()),
        Row::Off(_) | Row::Toggle { .. } => None,
    }
}

/// The picker's rows, or none when the picker is not open.
pub fn rows_now(state: &AppState) -> Vec<Row> {
    match stage(state) {
        Some(BulkStage::Choosing {
            on_type,
            everything,
            expanded,
            ..
        }) => choice_rows(on_type, everything, *expanded),
        _ => Vec::new(),
    }
}

pub(super) fn cursor_now(state: &AppState) -> usize {
    match stage(state) {
        Some(BulkStage::Choosing { cursor, .. }) => *cursor,
        _ => 0,
    }
}

pub(super) fn set_message(state: &mut AppState, text: Option<String>) {
    if let Some(BulkEdit {
        stage: BulkStage::Choosing { message, .. },
        ..
    }) = state.bulk.as_mut()
    {
        *message = text;
    }
}

pub(super) fn set_cursor(state: &mut AppState, to: usize) {
    if let Some(BulkEdit {
        stage: BulkStage::Choosing { cursor, .. },
        ..
    }) = state.bulk.as_mut()
    {
        *cursor = to;
    }
}

pub(super) fn is_active_space(state: &AppState, space: &SpaceId) -> bool {
    state.active_space().map(|active| &active.id) == Some(space)
}

pub(super) fn targets(state: &AppState) -> Vec<ObjectId> {
    state
        .bulk
        .as_ref()
        .map(|edit| edit.targets.clone())
        .unwrap_or_default()
}

pub(super) fn stage(state: &AppState) -> Option<&BulkStage> {
    state.bulk.as_ref().map(|edit| &edit.stage)
}

pub(super) fn set_stage(state: &mut AppState, stage: BulkStage) {
    if let Some(edit) = state.bulk.as_mut() {
        edit.stage = stage;
    }
}

pub(super) fn value_draft(state: &mut AppState) -> Option<&mut String> {
    match &mut state.bulk.as_mut()?.stage {
        BulkStage::Value { draft, error, .. } => {
            *error = None;
            Some(draft)
        }
        _ => None,
    }
}

pub(super) fn value_text(state: &AppState) -> Option<(Property, String)> {
    match stage(state)? {
        BulkStage::Value {
            property, draft, ..
        } => Some((property.clone(), draft.trim().to_owned())),
        _ => None,
    }
}

pub(super) fn set_value_error(state: &mut AppState, text: String) {
    if let Some(BulkStage::Value { error, .. }) = state.bulk.as_mut().map(|edit| &mut edit.stage) {
        *error = Some(text);
    }
}

pub(super) fn preview_typed(state: &mut AppState) -> Option<&mut String> {
    match &mut state.bulk.as_mut()?.stage {
        BulkStage::Preview { typed, error, .. } => {
            *error = None;
            Some(typed)
        }
        _ => None,
    }
}

pub(super) fn set_preview_error(state: &mut AppState, text: String) {
    if let Some(BulkStage::Preview { error, .. }) = state.bulk.as_mut().map(|edit| &mut edit.stage)
    {
        *error = Some(text);
    }
}
