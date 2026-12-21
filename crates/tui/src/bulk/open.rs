use std::collections::BTreeSet;

use anyterm_core::ObjectId;

use crate::state::{AppState, BulkEdit, BulkStage};

use crate::update::Cmd;

/// Which objects an edit applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// `e`: only the highlighted object.
    Highlighted,
    /// `g`: every selected object.
    Selection,
}

/// Opens the picker. Nothing is written yet.
pub fn start(state: &mut AppState, scope: Scope) -> Vec<Cmd> {
    let targets: Vec<ObjectId> = match scope {
        Scope::Highlighted => state
            .selected_object()
            .map(|object| vec![object.id.clone()])
            .unwrap_or_default(),
        Scope::Selection => state.selected.iter().cloned().collect(),
    };
    if targets.is_empty() {
        state.notice = Some(match scope {
            Scope::Highlighted => "no object is highlighted".to_owned(),
            Scope::Selection => "select objects with space first".to_owned(),
        });
        return vec![];
    }
    let Some(space) = state.active_space().map(|space| space.id.clone()) else {
        state.notice = Some("no space is active".to_owned());
        return vec![];
    };
    let type_keys = type_keys(state, &targets);
    state.info = None;
    state.bulk = Some(BulkEdit {
        targets,
        stage: BulkStage::Loading,
    });
    vec![Cmd::LoadChoices { space, type_keys }]
}

/// The distinct type keys of the targets, in key order.
pub(super) fn type_keys(state: &AppState, targets: &[ObjectId]) -> Vec<String> {
    let Some(objects) = state.objects.ready() else {
        return Vec::new();
    };
    let keys: BTreeSet<String> = objects
        .iter()
        .filter(|object| targets.contains(&object.id) && !object.type_key.is_empty())
        .map(|object| object.type_key.clone())
        .collect();
    keys.into_iter().collect()
}
