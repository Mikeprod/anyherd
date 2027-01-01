use super::*;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::access_flow;

use crate::bulk::{self, Scope};

use crate::copy_flow;

use crate::log_flow;

use crate::schema_flow::{self};

use crate::state::{AppState, Pane};

pub(super) fn on_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    // Windows reports key release as well as press; only presses act.
    if key.kind != KeyEventKind::Press {
        return vec![];
    }
    // A notice and the move log rows stay until the next key press. A key that fails
    // again sets the notice again.
    state.notice = None;
    state.warning = None;
    state.move_log = None;
    state.move_backup = None;
    // Only the key right after the Bin's reload hint can confirm the reload.
    let reload_confirmed = std::mem::take(&mut state.bin_reload_asked);
    match on_modal_key(state, key) {
        Some(cmds) => cmds,
        None => on_list_key(state, key, reload_confirmed),
    }
}

/// Keys for an open overlay or wizard. `None` when none is open, so the key goes to
/// the list.
fn on_modal_key(state: &mut AppState, key: KeyEvent) -> Option<Vec<Cmd>> {
    if state.help_open {
        if matches!(key.code, KeyCode::Char('?') | KeyCode::Esc) {
            state.help_open = false;
        }
        return Some(vec![]);
    }
    if state.profile_picker.is_some() {
        crate::profile_flow::on_key(state, key);
        return Some(vec![]);
    }
    if state.schema.is_some() {
        return Some(schema_flow::on_key(state, key));
    }
    if state.copy.is_some() {
        return Some(copy_flow::on_key(state, key));
    }
    if state.log.is_some() {
        return Some(log_flow::on_key(state, key));
    }
    if state.review.is_some() {
        if key.code == KeyCode::Enter {
            return Some(schema_flow::open(state));
        }
        crate::review::on_key(state, key);
        return Some(crate::move_flow::fetch_for_review(state));
    }
    if state.move_target.is_some() {
        return Some(crate::move_flow::on_target_key(state, key));
    }
    if state.move_load.is_some() {
        crate::move_flow::on_load_key(state, key);
        return Some(vec![]);
    }
    if state.bulk.is_some() {
        return Some(bulk::on_key(state, key));
    }
    if state.bin.is_some() {
        return Some(crate::bin_flow::on_key(state, key));
    }
    if state.filter_draft.is_some() {
        return Some(on_filter_key(state, key));
    }
    None
}

/// Keys for the list: the panes, the actions on the selection, and the Bin.
/// The three groups below are tried in order; each returns `None` for a key it does not own.
fn on_list_key(state: &mut AppState, key: KeyEvent, reload_confirmed: bool) -> Vec<Cmd> {
    // The Bin is read-only apart from restore and delete: move and edit wait for the normal list.
    if let Some(notice) = bin_refusal(state, key) {
        state.notice = Some(notice.to_owned());
        return vec![];
    }
    if write_action(state, key).is_some_and(|action| access_flow::refuse_write(state, action)) {
        return vec![];
    }
    on_app_key(state, key)
        .or_else(|| on_selection_key(state, key))
        .or_else(|| on_action_key(state, key, reload_confirmed))
        .unwrap_or_default()
}

/// The notice for a move or edit key pressed in the Bin, if any.
fn bin_refusal(state: &AppState, key: KeyEvent) -> Option<&'static str> {
    if !state.filter.shows_bin() {
        return None;
    }
    match key.code {
        KeyCode::Char('m') => Some(BIN_MOVE_REFUSED),
        KeyCode::Char('e' | 'g') => Some(BIN_EDIT_REFUSED),
        _ => None,
    }
}

/// The name of the action when the key starts one that writes to the active space.
/// `R` and `D` act in the Bin only.
fn write_action(state: &AppState, key: KeyEvent) -> Option<&'static str> {
    match key.code {
        KeyCode::Char('m') => Some("Moving"),
        KeyCode::Char('e' | 'g') => Some("Editing"),
        KeyCode::Char('R') if state.filter.shows_bin() => Some("Restoring"),
        KeyCode::Char('D') if state.filter.shows_bin() => Some("Deleting for good"),
        _ => None,
    }
}

/// Quit, the overlays and moving between panes.
fn on_app_key(state: &mut AppState, key: KeyEvent) -> Option<Vec<Cmd>> {
    let cmds = match key.code {
        // Quit is Ctrl+Q. A plain `q` does nothing on the list but says so.
        KeyCode::Char('q' | 'Q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            state.quit = true;
            vec![]
        }
        KeyCode::Char('q') => {
            state.warning = Some(QUIT_HINT.to_owned());
            vec![]
        }
        KeyCode::Char('m') => {
            crate::move_flow::start(state);
            vec![]
        }
        KeyCode::Char('L') => crate::log_flow::open(state),
        KeyCode::Char('p') => {
            crate::profile_flow::open(state);
            vec![]
        }
        KeyCode::Char('?') => {
            state.help_open = true;
            vec![]
        }
        KeyCode::Tab => {
            state.focus = state.focus.next();
            vec![]
        }
        KeyCode::BackTab => {
            state.focus = state.focus.prev();
            vec![]
        }
        KeyCode::Char('t') => {
            state.focus = Pane::Types;
            vec![]
        }
        // The ids are at the top of the preview, so the switch goes back there.
        KeyCode::Char('i') => {
            state.show_ids = !state.show_ids;
            state.preview_scroll = 0;
            vec![]
        }
        _ => return None,
    };
    Some(cmds)
}

/// Moving the highlight, filtering, and selecting objects.
fn on_selection_key(state: &mut AppState, key: KeyEvent) -> Option<Vec<Cmd>> {
    let cmds = match key.code {
        KeyCode::Char('j') | KeyCode::Down => move_selection(state, 1),
        KeyCode::Char('k') | KeyCode::Up => move_selection(state, -1),
        KeyCode::Char('/') => start_filter_edit(state),
        KeyCode::Char('F') => clear_filter(state),
        // Space acts on the focused pane only: filters by the highlighted type in
        // Types, selects the highlighted object in Objects, and does nothing elsewhere.
        KeyCode::Char(' ') => match state.focus {
            Pane::Types => filter_by_selected_type(state),
            Pane::Objects => toggle_selection(state),
            Pane::Spaces | Pane::Preview => vec![],
        },
        KeyCode::Char('a') => select_all_visible(state),
        KeyCode::Char('A') => clear_selection(state),
        KeyCode::PageDown => move_page(state, 1),
        KeyCode::PageUp => move_page(state, -1),
        _ => return None,
    };
    Some(cmds)
}

/// Reload, the bulk edit, the Bin actions, and the Caps Lock hint.
fn on_action_key(state: &mut AppState, key: KeyEvent, reload_confirmed: bool) -> Option<Vec<Cmd>> {
    let cmds = match key.code {
        KeyCode::Char('r') if state.filter.shows_bin() && !reload_confirmed => {
            state.bin_reload_asked = true;
            state.warning = Some(BIN_RELOAD_HINT.to_owned());
            vec![]
        }
        KeyCode::Char('r') => reload(state),
        KeyCode::Char('e') => bulk::start(state, Scope::Highlighted),
        KeyCode::Char('g') => bulk::start(state, Scope::Selection),
        KeyCode::Char('R') => crate::bin_flow::start(state, crate::bin_flow::BinOp::Restore),
        KeyCode::Char('D') => {
            crate::bin_flow::start(state, crate::bin_flow::BinOp::PermanentDelete)
        }
        // A capital that does nothing here, without Shift, is what Caps Lock sends.
        KeyCode::Char(ch)
            if ch.is_ascii_uppercase() && !key.modifiers.contains(KeyModifiers::SHIFT) =>
        {
            state.warning = Some(CAPS_LOCK_HINT.to_owned());
            vec![]
        }
        _ => return None,
    };
    Some(cmds)
}

/// Rows a PageUp or PageDown moves the preview by.
const PREVIEW_PAGE: isize = 10;

/// Scrolls the preview by `delta` rows, stopping at the last row of its text. The
/// stop is applied here, so a held key does not build up scroll past the end.
pub(super) fn scroll_preview(state: &mut AppState, delta: isize) -> Vec<Cmd> {
    let limit = crate::render::preview_top_limit(state);
    let shown = state.preview_scroll.min(limit);
    state.preview_scroll = shown.saturating_add_signed(delta).min(limit);
    vec![]
}

/// Moves by `pages` pages: the highlight in Objects, the text in Preview. The other
/// panes have no page keys.
fn move_page(state: &mut AppState, pages: isize) -> Vec<Cmd> {
    match state.focus {
        Pane::Objects => {
            let rows = isize::try_from(crate::render::object_page_rows(state).max(1)).unwrap_or(1);
            move_selection(state, pages * rows)
        }
        Pane::Preview => scroll_preview(state, pages * PREVIEW_PAGE),
        Pane::Spaces | Pane::Types => vec![],
    }
}

pub(super) fn move_selection(state: &mut AppState, delta: isize) -> Vec<Cmd> {
    match state.focus {
        Pane::Spaces => {
            let len = state.spaces.ready().map_or(0, Vec::len);
            let next = step(state.selected_space, len, delta);
            if next == state.selected_space {
                return vec![];
            }
            state.selected_space = next;
            select_space(state)
        }
        // Moving through types only moves the highlight. Nothing loads until `f`.
        // Row 0 is the Bin, always shown; the types follow when they are loaded.
        Pane::Types => {
            let len = 1 + state.types.ready().map_or(0, Vec::len);
            state.selected_type = step(state.selected_type, len, delta);
            vec![]
        }
        Pane::Objects => {
            let len = state.visible_objects().len();
            let next = step(state.selected_object, len, delta);
            if next == state.selected_object {
                return vec![];
            }
            state.selected_object = next;
            select_object(state)
        }
        Pane::Preview => scroll_preview(state, delta),
    }
}

/// Moves an index by `delta`, clamped to `0..len`.
pub(super) fn step(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let target = current as isize + delta;
    target.clamp(0, len as isize - 1) as usize
}
