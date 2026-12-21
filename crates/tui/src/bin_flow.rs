//! Restore and permanent delete of Bin objects: `R` and `D` in the Bin view.
//! Pure state here; the backend calls are in `bin_flow/perform.rs`.
//!
//! Both actions act on the selection, or on the highlighted object when nothing is
//! selected (as a move does), show a preview with the object names, and
//! run only when the typed count equals the number of objects. Restore is not
//! destructive. Permanent delete has no flag: every object is backed up before
//! it is deleted (`bin_flow/backup.rs`), and a failed backup stops the delete.

use std::path::PathBuf;

use anyterm_core::{ObjectId, ObjectSummary, SpaceId};
use crossterm::event::{KeyCode, KeyEvent};

use crate::bulk::objects_word;
use crate::state::{AppState, Load, UNTITLED};
use crate::update::Cmd;

mod backup;
mod perform;
mod restore_log;
#[cfg(test)]
pub(crate) mod tests;

pub use backup::backup_before_delete;
pub use perform::{delete_for_good, restore_into};

/// How many names the preview lists before it says "and N more".
const PREVIEW_NAMES: usize = 10;

/// The objects of one action, with the names the preview shows.
pub type Targets = Vec<(ObjectId, String)>;

/// Which action the modal runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Restore,
    PermanentDelete,
}

/// The modal open over the Bin. `running` is set once the Cmd is sent; keys do
/// nothing until the reply arrives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BinAction {
    pub op: BinOp,
    pub space: SpaceId,
    pub targets: Targets,
    pub typed: String,
    pub error: Option<String>,
    pub running: bool,
}

/// The outcome of a restore. `done` are the restored ids; `stopped` says why
/// the run ended early, if it did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RestoreReport {
    pub done: Vec<ObjectId>,
    pub stopped: Option<String>,
    /// The restore log, shown on the status line.
    pub log: Option<PathBuf>,
}

/// The outcome of a permanent delete. `created_in_app` are the names the key may
/// not delete (403 `not_created_by_this_key`); the run goes on past them.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DeleteReport {
    pub done: Vec<ObjectId>,
    pub created_in_app: Vec<String>,
    pub stopped: Option<String>,
    /// The backup written before the delete, shown on the status line.
    pub backup: Option<String>,
}

/// `R` or `D` on the Bin view. Outside the Bin it only says how to get there.
pub fn start(state: &mut AppState, op: BinOp) -> Vec<Cmd> {
    if !state.filter.shows_bin() {
        state.notice = Some("open the Bin first: space on the Bin row".to_owned());
        return vec![];
    }
    let Some(space) = state.active_space().map(|space| space.id.clone()) else {
        state.notice = Some("no space is active".to_owned());
        return vec![];
    };
    let targets: Targets = bin_targets(state)
        .into_iter()
        .map(|object| {
            let name = state.object_name(object);
            let name = if name.is_empty() {
                UNTITLED.to_owned()
            } else {
                name
            };
            (object.id.clone(), name)
        })
        .collect();
    if targets.is_empty() {
        state.notice = Some("select objects in the Bin with space, or highlight one".to_owned());
        return vec![];
    }
    state.info = None;
    state.bin = Some(BinAction {
        op,
        space,
        targets,
        typed: String::new(),
        error: None,
        running: false,
    });
    vec![]
}

/// Restores the objects, logging the restore under the data folder.
pub async fn restore<B: anyterm_backend::Backend>(
    backend: &B,
    space: &SpaceId,
    targets: &Targets,
) -> RestoreReport {
    let Some(data) = crate::runtime::copy_run::data_home() else {
        return RestoreReport {
            stopped: Some("no data folder: set XDG_DATA_HOME or HOME; nothing was restored".into()),
            ..RestoreReport::default()
        };
    };
    let started = crate::runtime::copy_run::unix_seconds();
    restore_into(backend, space, targets, &data, started).await
}

/// The objects `R` and `D` act on: the selected Bin objects, or else the highlighted one.
/// The same rule as a move (`move_flow::move_roots`).
fn bin_targets(state: &AppState) -> Vec<&ObjectSummary> {
    if state.selected.is_empty() {
        return state.selected_object().into_iter().collect();
    }
    state
        .visible_objects()
        .into_iter()
        .filter(|object| state.selected.contains(&object.id))
        .collect()
}

/// Keys while the modal is open. Esc closes it until the run starts.
pub fn on_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    let Some(action) = state.bin.as_mut() else {
        return vec![];
    };
    if action.running {
        return vec![];
    }
    match key.code {
        KeyCode::Esc => state.bin = None,
        KeyCode::Backspace => {
            action.typed.pop();
        }
        KeyCode::Char(ch) if ch.is_ascii_digit() => action.typed.push(ch),
        KeyCode::Enter => return confirm(state),
        _ => {}
    }
    vec![]
}

/// Enter: runs the action only when the typed count equals the number of objects.
pub fn confirm(state: &mut AppState) -> Vec<Cmd> {
    let Some(action) = state.bin.as_mut() else {
        return vec![];
    };
    let count = action.targets.len();
    if action.typed.parse::<usize>().ok() != Some(count) {
        action.error = Some(format!(
            "type {count} and press enter to {}",
            verb(action.op)
        ));
        return vec![];
    }
    action.running = true;
    action.error = None;
    let space = action.space.clone();
    let targets = action.targets.clone();
    vec![match action.op {
        BinOp::Restore => Cmd::RestoreObjects { space, targets },
        BinOp::PermanentDelete => Cmd::DeleteForGood { space, targets },
    }]
}

/// The restore finished. Closes the modal, clears the restored selection and reloads the Bin.
pub fn on_restored(state: &mut AppState, space: SpaceId, report: RestoreReport) -> Vec<Cmd> {
    state.bin = None;
    state.move_log = report.log.as_ref().map(|path| path.display().to_string());
    state.move_backup = None;
    state.selected.retain(|id| !report.done.contains(id));
    let count = report.done.len();
    if count > 0 {
        state.info = Some(format!("restored {}", objects_word(count)));
    }
    state.notice = report.stopped;
    reload_bin(state, space)
}

/// The permanent delete finished. Closes the modal and reports the names the key could not delete.
pub fn on_deleted(state: &mut AppState, space: SpaceId, report: DeleteReport) -> Vec<Cmd> {
    state.bin = None;
    state.move_log = None;
    state.move_backup = report.backup;
    state.selected.retain(|id| !report.done.contains(id));
    let count = report.done.len();
    if count > 0 {
        state.info = Some(format!("deleted {} for good", objects_word(count)));
    }
    let mut lines: Vec<String> = report
        .created_in_app
        .iter()
        .map(|name| created_in_app_line(name))
        .collect();
    lines.extend(report.stopped);
    state.notice = (!lines.is_empty()).then(|| lines.join("; "));
    reload_bin(state, space)
}

/// The line shown for an object the key cannot delete.
pub fn created_in_app_line(name: &str) -> String {
    format!("{name} was created in the app; delete it in the app")
}

/// Reloads the Bin when it is still the list on screen for `space`.
fn reload_bin(state: &mut AppState, space: SpaceId) -> Vec<Cmd> {
    let showing = state.active_space().map(|active| &active.id) == Some(&space);
    if !(showing && state.filter.shows_bin()) {
        return vec![];
    }
    state.objects = Load::Loading;
    vec![Cmd::LoadBin { space }]
}

/// The verb of the typed-count prompt.
pub fn verb(op: BinOp) -> &'static str {
    match op {
        BinOp::Restore => "restore",
        BinOp::PermanentDelete => "delete for good",
    }
}

/// The modal's lines: the action, the names (capped), the typed prompt and any error.
pub fn preview_lines(action: &BinAction) -> Vec<String> {
    let count = action.targets.len();
    let mut lines = vec![match action.op {
        BinOp::Restore => format!(
            "Restore {} from the Bin. Nothing is deleted.",
            objects_word(count)
        ),
        BinOp::PermanentDelete => format!(
            "Delete {} for good. Each is backed up before it is deleted.",
            objects_word(count)
        ),
    }];
    if action.running {
        lines.push(format!("{}...", verb_progress(action.op)));
        return lines;
    }
    for (_, name) in action.targets.iter().take(PREVIEW_NAMES) {
        lines.push(format!("  {name}"));
    }
    let hidden = count.saturating_sub(PREVIEW_NAMES);
    if hidden > 0 {
        lines.push(format!("  ... and {hidden} more"));
    }
    lines.push(format!(
        "Type {count} and press enter to {}: {}_",
        verb(action.op),
        action.typed
    ));
    if let Some(error) = &action.error {
        lines.push(error.clone());
    }
    lines.push("esc cancels".to_owned());
    lines
}

fn verb_progress(op: BinOp) -> &'static str {
    match op {
        BinOp::Restore => "Restoring",
        BinOp::PermanentDelete => "Deleting for good",
    }
}
