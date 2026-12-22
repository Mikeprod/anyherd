use super::*;

use anyherd_core::ObjectId;

use anyherd_move::DefaultDecision;

use crossterm::event::{KeyCode, KeyEvent};

use crate::schema_flow::Held;

use crate::state::AppState;

use crate::update::Cmd;

/// Keys while the copy screen is open. It is modal: every key is handled here.
pub fn on_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    if let Some(cmds) = pending_answer_key(state, key.code) {
        return cmds;
    }
    let Some(screen) = state.copy.as_ref() else {
        return vec![];
    };
    match screen.stage {
        CopyStage::Running => vec![],
        CopyStage::Checking => {
            if key.code == KeyCode::Esc {
                state.copy = None;
            }
            vec![]
        }
        CopyStage::Ready { .. } => ready_key(state, key.code),
    }
}

/// While a template or a default waits for its answer, its keys come first. `None`
/// when no answer is pending or the key is not one that answers it.
fn pending_answer_key(state: &mut AppState, code: KeyCode) -> Option<Vec<Cmd>> {
    let ready = matches!(
        state.copy.as_ref().map(|screen| &screen.stage),
        Some(CopyStage::Ready { .. })
    );
    if !ready {
        return None;
    }
    if let Some(source) = pending_template(state) {
        if let Some(cmds) = template_key(state, &source, code) {
            return Some(cmds);
        }
    }
    if let Some(source) = pending_default(state) {
        if let Some(cmds) = default_key(state, &source, code) {
            return Some(cmds);
        }
    }
    None
}

/// The keys of the copy screen once it is ready for the typed count and the choices.
fn ready_key(state: &mut AppState, code: KeyCode) -> Vec<Cmd> {
    match code {
        KeyCode::Esc => {
            state.copy = None;
            vec![]
        }
        KeyCode::Backspace => {
            if let Some(typed) = typed_mut(state) {
                typed.pop();
            }
            set_error(state, None);
            vec![]
        }
        KeyCode::Char(ch) if ch.is_ascii_digit() => {
            type_digit(state, ch);
            vec![]
        }
        KeyCode::Char('m') => {
            set_action(state, CopyAction::Move);
            vec![]
        }
        KeyCode::Char('k') => {
            set_action(state, CopyAction::Copy);
            vec![]
        }
        KeyCode::Char('P') => {
            set_action(state, CopyAction::MoveForGood);
            vec![]
        }
        KeyCode::Char('c') if has_duplicates(state) => {
            set_confirmed(state);
            vec![]
        }
        KeyCode::Char('h') if has_duplicates(state) => hold_duplicates(state),
        KeyCode::Char('v') if has_duplicates(state) => {
            toggle_compare(state);
            vec![]
        }
        KeyCode::Enter => confirm(state),
        _ => vec![],
    }
}

/// A digit of the typed count, up to six digits. It is refused until the action is chosen.
fn type_digit(state: &mut AppState, ch: char) {
    if !action_chosen(state) {
        set_error(
            state,
            Some("Press m, k or P first, then type the number.".to_owned()),
        );
        return;
    }
    if let Some(typed) = typed_mut(state) {
        if typed.len() < 6 {
            typed.push(ch);
        }
    }
    set_error(state, None);
}

/// Keys while a template waits for its answer: `m` copies it as new, `d` holds it
/// out. Esc, `c`, `h` and `v` keep their usual meaning, so `None` is returned for
/// them. Every other key is refused until the template is answered.
fn template_key(state: &mut AppState, source: &ObjectId, code: KeyCode) -> Option<Vec<Cmd>> {
    match code {
        KeyCode::Esc | KeyCode::Char('c' | 'h' | 'v') => None,
        KeyCode::Char('m') => {
            answer_as_new(state, source);
            Some(vec![])
        }
        KeyCode::Char('d') => Some(hold_template(state, source)),
        _ => {
            set_error(
                state,
                Some("Answer the template first: m copies it as new, d drops it.".to_owned()),
            );
            Some(vec![])
        }
    }
}

/// Keys while a default waits for its answer: `y` makes the moved template the
/// default, `n` keeps the target's. Esc, `c`, `h` and `v` keep their usual meaning.
/// Every other key, Enter included, is refused until the default is answered.
fn default_key(state: &mut AppState, source: &ObjectId, code: KeyCode) -> Option<Vec<Cmd>> {
    match code {
        KeyCode::Esc | KeyCode::Char('c' | 'h' | 'v') => None,
        KeyCode::Char('y') => {
            answer_default(state, source, true);
            Some(vec![])
        }
        KeyCode::Char('n') => {
            answer_default(state, source, false);
            Some(vec![])
        }
        _ => {
            set_error(
                state,
                Some(
                    "Answer the default first: y makes it the default, n keeps the target's."
                        .to_owned(),
                ),
            );
            Some(vec![])
        }
    }
}

/// `y` or `n` on a default: the answer is kept for the run, about the default the
/// screen showed.
pub(super) fn answer_default(state: &mut AppState, source: &ObjectId, replace: bool) {
    let Some(screen) = state.copy.as_mut() else {
        return;
    };
    let Some(current) = screen
        .defaults
        .iter()
        .find(|conflict| &conflict.source == source)
        .map(|conflict| conflict.current.clone())
    else {
        return;
    };
    screen.default_answers.push(DefaultDecision {
        source: source.clone(),
        current,
        replace,
    });
    if let CopyStage::Ready { error, .. } = &mut screen.stage {
        *error = None;
    }
}

/// `m` on a template: it is copied as a new one, beside the target's.
pub(super) fn answer_as_new(state: &mut AppState, source: &ObjectId) {
    if let Some(screen) = state.copy.as_mut() {
        if !screen.as_new.contains(source) {
            screen.as_new.push(source.clone());
        }
        if let CopyStage::Ready { error, .. } = &mut screen.stage {
            *error = None;
        }
    }
}

/// `d` on a template: it is held out, as a duplicate is, and the copy is opened
/// again. The object is then copied without its template link.
pub(super) fn hold_template(state: &mut AppState, source: &ObjectId) -> Vec<Cmd> {
    let Some(screen) = state.copy.take() else {
        return vec![];
    };
    let Some(conflict) = screen
        .templates
        .iter()
        .find(|t| &t.source == source)
        .cloned()
    else {
        state.copy = Some(screen);
        return vec![];
    };
    let mut held = screen.held.clone();
    held.push(Held {
        id: source.clone(),
        name: conflict.name,
        type_key: conflict.type_key,
        reason: "a template with its name is in the target with other content".to_owned(),
    });
    open(state, &held)
}

/// `m` (move) or `k` (copy): what the run does with the originals.
/// Whether the originals' action is chosen. The count is typed only after this.
pub(super) fn action_chosen(state: &AppState) -> bool {
    state
        .copy
        .as_ref()
        .is_some_and(|screen| screen.action.is_some())
}

pub(super) fn set_action(state: &mut AppState, action: CopyAction) {
    if let Some(screen) = state.copy.as_mut() {
        if let CopyStage::Ready { error, .. } = &mut screen.stage {
            *error = None;
        }
        screen.action = Some(action);
    }
}

/// `v`: shows or hides the comparison of each duplicate with the objects it matches.
pub(super) fn toggle_compare(state: &mut AppState) {
    if let Some(screen) = state.copy.as_mut() {
        if let CopyStage::Ready { compare, .. } = &mut screen.stage {
            *compare = !*compare;
        }
    }
}

/// `c`: the duplicates are copied anyway.
pub(super) fn set_confirmed(state: &mut AppState) {
    if let Some(screen) = state.copy.as_mut() {
        if let CopyStage::Ready {
            confirmed, error, ..
        } = &mut screen.stage
        {
            *confirmed = true;
            *error = None;
        }
    }
}

/// `h`: the duplicates are held out, as the approval holds out types, and the
/// copy is opened again on the rest of the plan.
pub(super) fn hold_duplicates(state: &mut AppState) -> Vec<Cmd> {
    let Some(screen) = state.copy.take() else {
        return vec![];
    };
    let CopyStage::Ready { duplicates, .. } = &screen.stage else {
        return vec![];
    };
    let mut held = screen.held.clone();
    held.extend(duplicates.iter().map(|duplicate| Held {
        id: duplicate.source.clone(),
        name: duplicate.name.clone(),
        type_key: duplicate.type_key.clone(),
        reason: "an object with its name is already in the target".to_owned(),
    }));
    open(state, &held)
}

/// Enter: starts the copy only when every duplicate is answered and the typed
/// count matches the objects to copy.
pub(super) fn confirm(state: &mut AppState) -> Vec<Cmd> {
    let Some(screen) = state.copy.as_mut() else {
        return vec![];
    };
    let count = screen.plan.copy_count();
    let action = screen.action;
    let as_new = screen.as_new.clone();
    let CopyStage::Ready {
        typed,
        error,
        duplicates,
        confirmed,
        ..
    } = &mut screen.stage
    else {
        return vec![];
    };
    let Some(action) = action else {
        *error = Some(
            "Press m (move: the originals go to the source Bin), P (move and delete them for good) or k (copy: they stay) first."
                .to_owned(),
        );
        return vec![];
    };
    if !duplicates.is_empty() && !*confirmed {
        *error = Some("Press c (copy anyway) or h (hold out) first.".to_owned());
        return vec![];
    }
    if typed.parse::<usize>().ok() != Some(count) {
        *error = Some(format!(
            "you typed {typed:?}. Type {count} to {} and press Enter",
            action.verb()
        ));
        return vec![];
    }
    let mut confirmed_sources: Vec<ObjectId> = duplicates
        .iter()
        .map(|duplicate| duplicate.source.clone())
        .collect();
    confirmed_sources.extend(as_new);
    screen.stage = CopyStage::Running;
    vec![Cmd::RunCopy {
        source: screen.source.clone(),
        target: screen.target.clone(),
        plan: screen.plan.clone(),
        roots: screen.roots.clone(),
        confirmed: confirmed_sources,
        defaults: screen.default_answers.clone(),
        action: action.source_action(),
        names: screen.names.clone(),
    }]
}
