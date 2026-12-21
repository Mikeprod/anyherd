use super::*;

use crossterm::event::{KeyCode, KeyEvent};

/// Keys while the log screen is open. It is modal: every key is handled here.
/// Esc goes back from a log to the list, and from the list it closes the screen.
pub fn on_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    let Some(screen) = state.log.as_ref() else {
        return vec![];
    };
    if screen.open.is_some() {
        return on_open_key(state, key);
    }
    match key.code {
        KeyCode::Esc => {
            state.log = None;
            vec![]
        }
        KeyCode::Char('j') | KeyCode::Down => {
            move_cursor(state, 1);
            vec![]
        }
        KeyCode::Char('k') | KeyCode::Up => {
            move_cursor(state, -1);
            vec![]
        }
        KeyCode::Enter => open_selected(state),
        _ => vec![],
    }
}

fn on_open_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    match key.code {
        KeyCode::Esc => {
            if let Some(screen) = state.log.as_mut() {
                screen.open = None;
            }
        }
        KeyCode::Char('j') | KeyCode::Down => scroll_open(state, 1),
        KeyCode::Char('k') | KeyCode::Up => scroll_open(state, -1),
        _ => {}
    }
    vec![]
}
