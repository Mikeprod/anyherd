//! The only module that performs IO: terminal, input events and backend calls.
//! Results come back to the loop as `Msg`s, so `update` and `render` stay pure.

use std::sync::Arc;

use anyherd_backend::Backend;
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use tokio::sync::mpsc::{self};

use crate::state::{AppState, ProfileInfo};
use crate::update::Msg;
mod backends;
pub(crate) mod copy_run;
mod event_loop;
#[cfg(test)]
mod live_tests;
mod loads;
mod locate;
mod logs;
mod perform;
mod switch;

#[cfg(test)]
use anyherd_move::copy_run::copy_objects;
use anyherd_move::copy_run::copy_objects_decided;
use backends::Backends;
use copy_run::*;
use event_loop::*;
use loads::*;
use locate::*;
use logs::*;
pub(crate) use perform::perform;

/// One profile the TUI can switch to. `backend` is `None` when no key is saved for
/// the profile yet, so it is listed but cannot be used.
pub struct ProfileBackend<B> {
    pub name: String,
    pub prod: bool,
    pub backend: Option<B>,
}

/// Why the TUI stopped with an error. The binary shows its message as it is.
#[derive(Debug, thiserror::Error)]
pub enum TuiError {
    #[error("the active profile has no API key")]
    NoActiveKey,
    #[error(transparent)]
    Terminal(#[from] std::io::Error),
}

/// Runs the app on the profile at `active`, which must have a backend. A move's
/// originals are archived into the source Bin only after their copies verify, and
/// only when the user chooses a move on the copy screen (DESIGN.md section 7, step 9).
///
/// # Errors
///
/// Returns [`TuiError::NoActiveKey`] when the active profile has no backend, and
/// [`TuiError::Terminal`] when the terminal cannot be drawn or read.
pub async fn run<B: Backend + 'static>(
    profiles: Vec<ProfileBackend<B>>,
    active: usize,
) -> Result<(), TuiError> {
    let usable = profiles
        .get(active)
        .is_some_and(|profile| profile.backend.is_some());
    if !usable {
        return Err(TuiError::NoActiveKey);
    }
    let mut state = AppState::new();
    state.profiles = profiles
        .iter()
        .map(|profile| ProfileInfo {
            name: profile.name.clone(),
            prod: profile.prod,
            usable: profile.backend.is_some(),
        })
        .collect();
    state.active_profile = active;
    let list = profiles
        .into_iter()
        .map(|profile| profile.backend.map(Arc::new))
        .collect();
    let mut backends = Backends::new(list, active);

    let (tx, mut rx) = mpsc::unbounded_channel::<Msg>();
    spawn_input_reader(tx.clone());

    let mut terminal = ratatui::init();
    // Mouse capture lets a click on the move log's path open the file. Shift-drag
    // still selects text in most terminals.
    let _ = crossterm::execute!(std::io::stdout(), EnableMouseCapture);
    let result = event_loop(&mut terminal, &mut state, &mut backends, &tx, &mut rx).await;
    let _ = crossterm::execute!(std::io::stdout(), DisableMouseCapture);
    ratatui::restore();
    result
}
