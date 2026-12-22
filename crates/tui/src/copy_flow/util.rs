use super::*;

use anyherd_core::{ObjectId, SpaceId};

use crate::state::{AppState, Load};

pub(super) fn has_duplicates(state: &AppState) -> bool {
    matches!(
        state.copy.as_ref().map(|screen| &screen.stage),
        Some(CopyStage::Ready { duplicates, .. }) if !duplicates.is_empty()
    )
}

/// The name of a space the user has loaded, or its ID when the list has no such space.
pub(super) fn space_name(state: &AppState, id: &SpaceId) -> String {
    match &state.spaces {
        Load::Ready(spaces) => spaces
            .iter()
            .find(|space| &space.id == id)
            .map_or_else(|| id.to_string(), |space| space.name.clone()),
        _ => id.to_string(),
    }
}

/// The first template the screen has not answered, if any.
pub(super) fn pending_template(state: &AppState) -> Option<ObjectId> {
    let screen = state.copy.as_ref()?;
    screen
        .templates
        .iter()
        .map(|template| &template.source)
        .find(|id| !screen.as_new.contains(id))
        .cloned()
}

/// The first default the screen has not answered, if any.
pub(super) fn pending_default(state: &AppState) -> Option<ObjectId> {
    let screen = state.copy.as_ref()?;
    screen
        .defaults
        .iter()
        .find(|conflict| {
            !screen
                .default_answers
                .iter()
                .any(|answer| answer.source == conflict.source)
        })
        .map(|conflict| conflict.source.clone())
}

pub(super) fn typed_mut(state: &mut AppState) -> Option<&mut String> {
    match &mut state.copy.as_mut()?.stage {
        CopyStage::Ready { typed, .. } => Some(typed),
        CopyStage::Checking | CopyStage::Running => None,
    }
}

pub(super) fn set_error(state: &mut AppState, message: Option<String>) {
    if let Some(screen) = state.copy.as_mut() {
        if let CopyStage::Ready { error, .. } = &mut screen.stage {
            *error = message;
        }
    }
}
