use super::*;

use std::collections::BTreeSet;

use anyherd_backend::ObjectPage;
use anyherd_core::{ObjectId, ObjectSummary, ObjectType, Space, SpaceId};

use crate::state::{AppState, Load};

pub(super) fn on_spaces_loaded(
    state: &mut AppState,
    result: Result<Vec<Space>, String>,
) -> Vec<Cmd> {
    match result {
        Ok(spaces) => {
            let ids: Vec<SpaceId> = spaces.iter().map(|space| space.id.clone()).collect();
            state.spaces = Load::Ready(spaces);
            state.selected_space = 0;
            let mut cmds = select_space(state);
            if !ids.is_empty() {
                cmds.push(Cmd::LoadAccess(ids));
            }
            cmds
        }
        Err(error) => {
            state.spaces = Load::Failed(error.clone());
            state.notice = Some(error);
            vec![]
        }
    }
}

/// Starts loading the types and objects of the active space, and clears what
/// depended on the previous one (including any type filter).
pub(super) fn select_space(state: &mut AppState) -> Vec<Cmd> {
    state.selected_object = 0;
    state.selected_type = 0;
    state.type_filter = None;
    state.detail = Load::Idle;
    state.preview_scroll = 0;
    clear_bar(state);
    match state.active_space().map(|space| space.id.clone()) {
        Some(id) => {
            state.types = Load::Loading;
            let mut cmds = vec![Cmd::LoadTypes(id)];
            cmds.extend(load_objects(state));
            cmds
        }
        None => {
            state.types = Load::Idle;
            load_objects(state)
        }
    }
}

/// Starts loading the objects of the active space, under the current type filter.
/// Any pages still coming for the previous list are dropped when they arrive.
pub(super) fn load_objects(state: &mut AppState) -> Vec<Cmd> {
    state.objects_generation += 1;
    state.objects_next = None;
    state.removed_seen.clear();
    match state.active_space().map(|space| space.id.clone()) {
        Some(space) if state.filter.shows_bin() => {
            state.objects = Load::Loading;
            vec![Cmd::LoadBin { space }]
        }
        Some(space) => {
            state.objects = Load::Loading;
            vec![Cmd::LoadObjects {
                space,
                type_key: state.type_filter.as_ref().map(|t| t.key.clone()),
                generation: state.objects_generation,
                offset: 0,
            }]
        }
        None => {
            state.objects = Load::Idle;
            vec![]
        }
    }
}

pub(super) fn on_types_loaded(
    state: &mut AppState,
    space: SpaceId,
    result: Result<Vec<ObjectType>, String>,
) -> Vec<Cmd> {
    if state.active_space().map(|active| &active.id) != Some(&space) {
        return vec![];
    }
    state.types = match result {
        Ok(types) => Load::Ready(types),
        Err(error) => {
            state.notice = Some(error.clone());
            Load::Failed(error)
        }
    };
    vec![]
}

/// One page of the object list. The first page replaces the list; the next pages
/// are appended, and each asks for the page after it until the list is complete.
/// A page from a list the user has left (another space, filter or reload) is dropped.
pub(super) fn on_objects_loaded(
    state: &mut AppState,
    space: SpaceId,
    type_key: Option<String>,
    generation: u64,
    offset: usize,
    result: Result<ObjectPage, String>,
) -> Vec<Cmd> {
    let current_key = state.type_filter.as_ref().map(|t| t.key.clone());
    if generation != state.objects_generation
        || state.active_space().map(|active| &active.id) != Some(&space)
        || current_key != type_key
    {
        return vec![];
    }
    match result {
        Ok(page) => {
            let next = page.next;
            let items = hide_removed(state, page.items, next.is_none());
            let mut cmds = if offset == 0 {
                show_objects(state, space.clone(), Ok(items))
            } else {
                append_objects(state, &space, items)
            };
            state.objects_next = next;
            if let Some(offset) = next {
                cmds.push(Cmd::LoadObjects {
                    space,
                    type_key,
                    generation,
                    offset,
                });
            }
            cmds
        }
        Err(error) if offset == 0 => show_objects(state, space, Err(error)),
        Err(error) => {
            // The rows already listed stay; the rest is reported, not retried.
            state.objects_next = None;
            state.notice = Some(format!("the rest of the objects did not load: {error}"));
            vec![]
        }
    }
}

/// Drops the objects a move deleted from a page. They are forgotten once a
/// complete list (`last`) is loaded without them, since the API has caught up.
fn hide_removed(state: &mut AppState, items: Vec<ObjectSummary>, last: bool) -> Vec<ObjectSummary> {
    let listed: Vec<ObjectId> = items
        .iter()
        .filter(|object| state.removed_objects.contains(&object.id))
        .map(|object| object.id.clone())
        .collect();
    state.removed_seen.extend(listed);
    if last {
        let seen = state.removed_seen.clone();
        state.removed_objects.retain(|id| seen.contains(id));
    }
    items
        .into_iter()
        .filter(|object| !state.removed_objects.contains(&object.id))
        .collect()
}

/// Adds a later page to the loaded list, and asks for the names of the new
/// objects that have none. An object already listed is not added again: the last
/// page's unlisted types can find an object an earlier page listed.
fn append_objects(state: &mut AppState, space: &SpaceId, items: Vec<ObjectSummary>) -> Vec<Cmd> {
    let Load::Ready(objects) = &state.objects else {
        return vec![];
    };
    let mut listed: BTreeSet<ObjectId> = objects.iter().map(|object| object.id.clone()).collect();
    let fresh: Vec<ObjectSummary> = items
        .into_iter()
        .filter(|object| listed.insert(object.id.clone()))
        .collect();
    let unlabelled = unlabelled_ids(state, &fresh);
    if let Load::Ready(objects) = &mut state.objects {
        objects.extend(fresh);
    }
    labels_cmd(space, unlabelled)
}

/// The ids of the objects with no name and no label yet, for the label loader.
fn unlabelled_ids(state: &AppState, objects: &[ObjectSummary]) -> Vec<ObjectId> {
    objects
        .iter()
        .filter(|object| object.name.is_empty() && !state.labels.contains_key(&object.id))
        .map(|object| object.id.clone())
        .collect()
}

fn labels_cmd(space: &SpaceId, ids: Vec<ObjectId>) -> Vec<Cmd> {
    if ids.is_empty() {
        return vec![];
    }
    vec![Cmd::LoadLabels {
        space: space.clone(),
        ids,
    }]
}

/// The Bin reply. Ignored unless the Bin is still the filter for this space.
pub(super) fn on_bin_loaded(
    state: &mut AppState,
    space: SpaceId,
    result: Result<Vec<ObjectSummary>, String>,
) -> Vec<Cmd> {
    if state.active_space().map(|active| &active.id) != Some(&space) || !state.filter.shows_bin() {
        return vec![];
    }
    show_objects(state, space, result)
}

/// Shows a loaded list, or the error that replaced it, and selects the first row.
pub(super) fn show_objects(
    state: &mut AppState,
    space: SpaceId,
    result: Result<Vec<ObjectSummary>, String>,
) -> Vec<Cmd> {
    match result {
        Ok(objects) => {
            let unlabelled = unlabelled_ids(state, &objects);
            state.opened.insert(space.clone());
            state.objects = Load::Ready(objects);
            prune_selection(state);
            state.selected_object = 0;
            let mut cmds = select_object(state);
            cmds.extend(labels_cmd(&space, unlabelled));
            cmds
        }
        Err(error) => {
            state.objects = Load::Failed(error.clone());
            state.detail = Load::Idle;
            state.preview_scroll = 0;
            state.notice = Some(error);
            vec![]
        }
    }
}
