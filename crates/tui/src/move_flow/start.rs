use super::*;

use std::collections::{BTreeMap, BTreeSet};

use anyherd_core::plan::{Decisions, Graph};

use anyherd_core::{ObjectId, Space};

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::AppState;

use crate::update::Cmd;

/// `m`: the selection if there is one, else the highlighted object. Opens the picker.
pub fn start(state: &mut AppState) {
    let roots = move_roots(state);
    if roots.is_empty() {
        state.notice = Some("select objects with space first, or highlight one".to_owned());
        return;
    }
    let Some(source) = state.active_space().map(|space| space.id.clone()) else {
        state.notice = Some("no space is active".to_owned());
        return;
    };
    let spaces: Vec<Space> = state
        .spaces
        .ready()
        .map(|all| all.iter().filter(|s| s.id != source).cloned().collect())
        .unwrap_or_default();
    if spaces.is_empty() {
        state.notice = Some("there is no other space to move to".to_owned());
        return;
    }
    state.info = None;
    state.move_target = Some(MoveTarget {
        roots,
        spaces,
        cursor: 0,
    });
}

pub(super) fn move_roots(state: &AppState) -> Vec<ObjectId> {
    if !state.selected.is_empty() {
        return state.selected.iter().cloned().collect();
    }
    state
        .selected_object()
        .map(|object| vec![object.id.clone()])
        .unwrap_or_default()
}

/// Keys in the target picker. Enter chooses the space and starts the reads.
pub fn on_target_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    let Some(picker) = state.move_target.as_mut() else {
        return vec![];
    };
    match key.code {
        KeyCode::Esc => {
            state.move_target = None;
            vec![]
        }
        KeyCode::Down | KeyCode::Char('j') => {
            picker.cursor = (picker.cursor + 1).min(picker.spaces.len().saturating_sub(1));
            vec![]
        }
        KeyCode::Up | KeyCode::Char('k') => {
            picker.cursor = picker.cursor.saturating_sub(1);
            vec![]
        }
        KeyCode::Enter => choose_target(state),
        _ => vec![],
    }
}

pub(super) fn choose_target(state: &mut AppState) -> Vec<Cmd> {
    if let Some(name) = read_only_target(state) {
        state.notice = Some(format!(
            "your key can only read {name}. Choose a space it can write to."
        ));
        return vec![];
    }
    let Some(picker) = state.move_target.take() else {
        return vec![];
    };
    let Some(target) = picker.spaces.get(picker.cursor).map(|s| s.id.clone()) else {
        return vec![];
    };
    let Some(source) = state.active_space().map(|space| space.id.clone()) else {
        return vec![];
    };
    let asked: BTreeSet<ObjectId> = picker.roots.iter().cloned().collect();
    let cmd = Cmd::ReadMoveNodes {
        space: source.clone(),
        ids: picker.roots.clone(),
    };
    state.move_load = Some(MoveLoad {
        source,
        target,
        roots: picker.roots,
        graph: Graph::new(),
        asked,
        decisions: Decisions::new(),
        unreadable: BTreeSet::new(),
        checks: BTreeSet::new(),
        templates_asked: BTreeSet::new(),
        reuse: BTreeMap::new(),
    });
    vec![cmd]
}

/// The name of the highlighted target when the key can only read it.
fn read_only_target(state: &AppState) -> Option<String> {
    let picker = state.move_target.as_ref()?;
    let space = picker.spaces.get(picker.cursor)?;
    crate::access_flow::is_read_only(state, &space.id).then(|| space.name.clone())
}
