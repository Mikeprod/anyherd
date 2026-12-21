use super::*;

use anyterm_core::plan::Decision;

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::AppState;

/// Keys while the review is open. It is modal: it takes every key until Esc.
///
/// `m`, `r`, `d` answer for the highlighted row (Move, Reference, Drop). `M`, `R`,
/// `D` answer for every undecided row. `U` takes back every answer, and the selected
/// objects stay selected. `u` unselects a selected object, or takes back
/// an answer. Enter is not handled here: `update` opens
/// the step 0 approval (`schema_flow`). The copy itself runs in the executor.
pub fn on_key(state: &mut AppState, key: KeyEvent) {
    if state.review.is_none() {
        return;
    }
    match key.code {
        KeyCode::Esc => state.review = None,
        KeyCode::Down | KeyCode::Char('j') => move_cursor(state, 1),
        KeyCode::Up | KeyCode::Char('k') => move_cursor(state, -1),
        KeyCode::Char('m') => answer_highlighted(state, Decision::Move),
        KeyCode::Char('r') => answer_highlighted(state, Decision::Reference),
        KeyCode::Char('d') => answer_highlighted(state, Decision::Drop),
        KeyCode::Char('M') => answer_undecided(state, Decision::Move),
        KeyCode::Char('R') => answer_undecided(state, Decision::Reference),
        KeyCode::Char('D') => answer_undecided(state, Decision::Drop),
        KeyCode::Char('u') => undo_highlighted(state),
        KeyCode::Char('U') => clear_answers(state),
        _ => {}
    }
}

pub(super) fn move_cursor(state: &mut AppState, delta: isize) {
    if let Some(review) = state.review.as_mut() {
        review.move_cursor(delta);
    }
}

/// Answers the highlighted row. A Reference that the row cannot keep is not
/// recorded, and the notice says why.
pub(super) fn answer_highlighted(state: &mut AppState, decision: Decision) {
    let Some(review) = state.review.as_mut() else {
        return;
    };
    let Some(row) = review.highlighted() else {
        return;
    };
    if let Err(message) = review.decide(row.id, decision) {
        state.notice = Some(message.to_owned());
    }
}

/// Answers every undecided row. Rows that cannot keep a Reference are left
/// undecided when the answer is Reference, and the notice counts them.
pub(super) fn answer_undecided(state: &mut AppState, decision: Decision) {
    let Some(review) = state.review.as_mut() else {
        return;
    };
    let skipped = review.decide_undecided(decision);
    if skipped > 0 {
        let reason = if decision == Decision::Move {
            UNREADABLE_MOVE
        } else {
            NOT_A_MENTION
        };
        state.notice = Some(format!("{skipped} left undecided: {reason}"));
    }
}

/// `U` takes back every answer on a dependency, so each one is undecided again.
/// The selected objects stay selected.
pub(super) fn clear_answers(state: &mut AppState) {
    let Some(review) = state.review.as_mut() else {
        return;
    };
    review.clear_all_decisions();
}

/// `u` on a selected object unselects it, here and in the object list. On an
/// answered dependency it takes the answer back.
pub(super) fn undo_highlighted(state: &mut AppState) {
    let Some(review) = state.review.as_mut() else {
        return;
    };
    let Some(row) = review.highlighted() else {
        return;
    };
    if !row.root {
        review.clear_decision(&row.id);
        return;
    }
    match review.unselect_root(&row.id) {
        Ok(()) => {
            state.selected.remove(&row.id);
        }
        Err(message) => state.notice = Some(message.to_owned()),
    }
}
