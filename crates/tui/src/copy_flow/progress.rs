use super::*;

use anyterm_core::SpaceId;

use anyterm_move::Report;

use crate::copy_flow::CopyAction;
use crate::state::{AppState, Load};

/// One object of the run has a copy. Ignored unless the run is in flight on the
/// screen for this target, with the same number of objects, so a stale message
/// from a closed screen or another move changes nothing.
pub fn on_progress(state: &mut AppState, target: SpaceId, done: usize, total: usize) {
    let Some(screen) = state.copy.as_mut() else {
        return;
    };
    if screen.target != target
        || screen.stage != CopyStage::Running
        || screen.plan.to_move.len() != total
    {
        return;
    }
    screen.done = done;
}

/// The run ended. Stale results, for a screen that is closed or another target,
/// are ignored. The move is closed either way, and the log path is shown.
/// Returns true when the run removed originals (archived or deleted them), so the
/// caller can reload the list of the active space.
pub fn on_finished(
    state: &mut AppState,
    target: SpaceId,
    log: String,
    result: Result<Report, String>,
) -> bool {
    let Some(screen) = state.copy.as_ref() else {
        return false;
    };
    if screen.target != target || screen.stage != CopyStage::Running {
        return false;
    }
    let action = screen.action;
    state.copy = None;
    state.review = None;
    // An empty log means the run was refused before any record, and it left no file.
    state.move_log = (!log.is_empty()).then_some(log);
    state.move_backup = None;
    match result {
        Ok(report) => {
            let reused = if report.reused > 0 {
                format!(", {} already in the target", report.reused)
            } else {
                String::new()
            };
            state.info = Some(format!(
                "copied {} objects{reused}; {} links rewritten, {} dropped.{}{}",
                report.copied,
                report.links_rewritten,
                report.links_dropped,
                removed_text(report.deleted.len(), action),
                kept_text(report.kept.len()),
            ));
            state.move_backup = report
                .backup
                .as_deref()
                .map(|path| path.display().to_string());
            // The originals leave the list now, not when a reload finds them gone.
            state.removed_objects.extend(report.deleted.iter().cloned());
            if let Load::Ready(objects) = &mut state.objects {
                objects.retain(|object| !state.removed_objects.contains(&object.id));
            }
            !report.deleted.is_empty()
        }
        Err(error) => {
            let deleted = match action {
                Some(CopyAction::MoveForGood) => {
                    "Any originals deleted for good before the failure are listed in the move log, if one was written."
                }
                Some(CopyAction::Move) => {
                    "Any originals archived before the failure are listed in the move log, if one was written."
                }
                _ => "Nothing was deleted.",
            };
            state.notice = Some(format!("the copy stopped: {error}. {deleted}"));
            // A failed move may have archived or deleted some originals before it stopped.
            matches!(action, Some(CopyAction::Move | CopyAction::MoveForGood))
        }
    }
}

/// The result line's part for the originals removed, if any: archived into the
/// source Bin, or deleted for good.
fn removed_text(count: usize, action: Option<CopyAction>) -> String {
    match (count, action) {
        (0, _) => String::new(),
        (n, Some(CopyAction::MoveForGood)) => format!(" Deleted {n} originals for good."),
        (n, _) => format!(" Archived {n} originals into the source Bin."),
    }
}

/// The result line's part for the originals kept because an object outside the
/// move still links to them, if any.
fn kept_text(count: usize) -> String {
    match count {
        0 => String::new(),
        n => format!(" Kept {n} originals that an object outside the move still links to."),
    }
}
