//! Pure state transitions. `update` changes the state and returns the side
//! effects it wants (`Cmd`s). It never performs IO (CLAUDE.md rule 4).

use crate::bulk::{self};
use crate::copy_flow;
use crate::log_flow;
use crate::schema_flow::{self};
use crate::state::{AppState, Load};

/// Shown when move (`m`) is pressed in the Bin.
const BIN_MOVE_REFUSED: &str =
    "Moving is not allowed in the Bin. The Bin allows only [R] restore and [D] delete for good.";

/// Shown when a plain `q` is pressed on the list, where quit is Ctrl+Q.
const QUIT_HINT: &str = "Did you mean ctrl+q to quit?";
/// Shown when a capital letter arrives without Shift on the list: Caps Lock is on.
const CAPS_LOCK_HINT: &str = "Caps Lock is on: press the key in lowercase, or turn Caps Lock off";

/// Shown when reload (`r`) is pressed in the Bin, where restore is `R`.
const BIN_RELOAD_HINT: &str =
    "Restore is [R], not [r]. Select objects with [space], then press [R]. Press [r] again to reload.";

/// Shown when edit (`e` or `g`) is pressed in the Bin.
const BIN_EDIT_REFUSED: &str =
    "Editing is not allowed in the Bin. The Bin allows only [R] restore and [D] delete for good.";

mod detail;
mod filter;
mod keys;
mod msg;
mod selection;
mod spaces;
#[cfg(test)]
mod tests;

use detail::*;
use filter::*;
use keys::*;
pub use msg::Cmd;
pub use msg::Msg;
pub use msg::ObjectFailure;
use selection::*;
use spaces::*;

/// Applies one message. Input and navigation are handled here; the results of
/// reads and of writes go to `on_loaded` and `on_result`.
pub fn update(state: &mut AppState, msg: Msg) -> Vec<Cmd> {
    match msg {
        Msg::Init => reload(state),
        Msg::Key(key) => on_key(state, key),
        Msg::ProfileSwitched(index) => crate::profile_flow::on_switched(state, index),
        Msg::Click { .. } => vec![],
        Msg::RestoreFinished { .. }
        | Msg::DeleteFinished { .. }
        | Msg::PropertyWritten { .. }
        | Msg::SchemaLoaded { .. }
        | Msg::SchemaApplied { .. }
        | Msg::DuplicatesFound { .. }
        | Msg::CopyProgress { .. }
        | Msg::CopyFinished { .. } => on_result(state, msg),
        _ => on_loaded(state, msg),
    }
}

/// Handles the data that reads bring back: spaces, types, objects, details and so on.
fn on_loaded(state: &mut AppState, msg: Msg) -> Vec<Cmd> {
    match msg {
        Msg::SpacesLoaded(result) => on_spaces_loaded(state, result),
        Msg::AccessLoaded(loaded) => {
            crate::access_flow::on_loaded(state, loaded);
            vec![]
        }
        Msg::TypesLoaded { space, result } => on_types_loaded(state, space, result),
        Msg::ObjectsLoaded {
            space,
            type_key,
            generation,
            offset,
            result,
        } => on_objects_loaded(state, space, type_key, generation, offset, result),
        Msg::BinLoaded { space, result } => on_bin_loaded(state, space, result),
        Msg::LabelsLoaded { space, labels } => on_labels_loaded(state, space, labels),
        Msg::DetailDue { request } => on_detail_due(state, request),
        Msg::DetailLoaded { id, result } => on_detail_loaded(state, id, result),
        Msg::DetailUnavailable { id, reason } => on_detail_unavailable(state, id, reason),
        Msg::ChoicesLoaded { space, result } => bulk::on_choices_loaded(state, space, result),
        Msg::TemplatesMatched {
            source,
            target,
            result,
        } => crate::move_flow::on_templates_matched(state, source, target, result),
        Msg::MoveNodesLoaded {
            space,
            result,
            archived,
            links,
            missing,
            gone,
        } => {
            if state.review.is_some() && state.move_load.is_none() {
                return crate::move_flow::on_review_fetched(
                    state, space, result, archived, links, missing, gone,
                );
            }
            if crate::move_flow::is_target_read(state, &space) {
                return crate::move_flow::on_target_loaded(state, space, missing, result);
            }
            crate::move_flow::mark_archived(state, &space, archived);
            crate::move_flow::mark_links(state, &space, links);
            let result = crate::move_flow::mark_missing(state, &space, missing, gone, result);
            crate::move_flow::on_nodes_loaded(state, space, result)
        }
        Msg::CurrentValuesLoaded { space, key, result } => {
            bulk::on_current_values_loaded(state, space, key, result)
        }
        Msg::MoveLogsLoaded(result) => {
            log_flow::on_listed(state, result);
            vec![]
        }
        Msg::MoveLogRead { path, result } => {
            log_flow::on_read(state, path, result);
            vec![]
        }
        _ => unreachable!("update sends only load results to on_loaded"),
    }
}

/// Handles the outcome of a write: a restore, a delete, a property write, a schema
/// step, a copy and its progress.
fn on_result(state: &mut AppState, msg: Msg) -> Vec<Cmd> {
    match msg {
        Msg::RestoreFinished { space, report } => {
            crate::bin_flow::on_restored(state, space, report)
        }
        Msg::DeleteFinished { space, report } => crate::bin_flow::on_deleted(state, space, report),
        Msg::PropertyWritten {
            key,
            total,
            written,
            error,
            failed_on,
            warnings,
        } => {
            bulk::on_written(state, key, total, written, error, failed_on, warnings);
            vec![]
        }
        Msg::SchemaLoaded { target, types } => schema_flow::on_loaded(state, target, types),
        Msg::SchemaApplied {
            target,
            total,
            result,
        } => schema_flow::on_applied(state, target, total, result),
        Msg::DuplicatesFound { target, result } => copy_flow::on_duplicates(state, target, result),
        Msg::CopyProgress {
            target,
            done,
            total,
        } => {
            copy_flow::on_progress(state, target, done, total);
            vec![]
        }
        Msg::CopyFinished {
            target,
            log,
            result,
        } => {
            // Originals that left the source are gone from its list, so the list is
            // reloaded under the current type filter. The filter itself is kept.
            if copy_flow::on_finished(state, target, log, result) {
                load_objects(state)
            } else {
                vec![]
            }
        }
        _ => unreachable!("update sends only write results to on_result"),
    }
}

pub(crate) fn reload(state: &mut AppState) -> Vec<Cmd> {
    state.spaces = Load::Loading;
    vec![Cmd::LoadSpaces]
}
