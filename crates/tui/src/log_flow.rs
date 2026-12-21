//! The move log screen (`L`, DESIGN.md section 5). It lists the logs in the moves
//! folder, newest first, and opens one to read its records. It is modal: while it
//! is open, keys go to it only. Pure: the reads are `Cmd`s, and their results come
//! back as `Msg`s.

mod keys;
#[cfg(test)]
mod tests;

pub use keys::on_key;

use std::path::PathBuf;

use anyterm_move::log::Record;

use crate::state::{AppState, Load};
use crate::update::Cmd;

/// One log in the moves folder, as the list shows it. `summary` says why the log
/// cannot be listed when it cannot be read or has no plan record.
#[derive(Debug, Clone, PartialEq)]
pub struct LogEntry {
    pub file: String,
    pub path: PathBuf,
    pub summary: Result<LogSummary, String>,
}

/// What a list line shows, taken from the log's plan record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogSummary {
    /// When the move started, in seconds since 1970 (UTC).
    pub started: u64,
    pub source: String,
    /// The target space of a move. `None` for a restore from the Bin.
    pub target: Option<String>,
    pub records: usize,
}

/// A log opened from the list: its records, or why they cannot be read.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenLog {
    pub file: String,
    pub path: PathBuf,
    pub records: Load<Vec<Record>>,
    /// The first record shown. `j` and `k` move it.
    pub scroll: usize,
}

/// The log screen. `open` is the log read on top of the list, when one is open.
#[derive(Debug, Clone, PartialEq)]
pub struct LogScreen {
    pub list: Load<Vec<LogEntry>>,
    pub cursor: usize,
    pub open: Option<OpenLog>,
}

impl LogScreen {
    fn new() -> Self {
        Self {
            list: Load::Loading,
            cursor: 0,
            open: None,
        }
    }
}

/// `L` in the main list: opens the screen and reads the moves folder.
pub fn open(state: &mut AppState) -> Vec<Cmd> {
    state.log = Some(LogScreen::new());
    vec![Cmd::LoadMoveLogs]
}

/// The moves folder was read. An error is shown on the screen in place of the list.
pub fn on_listed(state: &mut AppState, result: Result<Vec<LogEntry>, String>) {
    let Some(screen) = state.log.as_mut() else {
        return;
    };
    screen.list = match result {
        Ok(entries) => Load::Ready(entries),
        Err(error) => Load::Failed(error),
    };
    screen.cursor = 0;
}

/// A log was read. The reply is applied only when that log is still the one open.
pub fn on_read(state: &mut AppState, path: PathBuf, result: Result<Vec<Record>, String>) {
    let Some(open) = state.log.as_mut().and_then(|screen| screen.open.as_mut()) else {
        return;
    };
    if open.path != path {
        return;
    }
    open.records = match result {
        Ok(records) => Load::Ready(records),
        Err(error) => Load::Failed(error),
    };
}

/// Enter on a list line: opens that log and asks for its records.
pub(super) fn open_selected(state: &mut AppState) -> Vec<Cmd> {
    let Some(screen) = state.log.as_mut() else {
        return vec![];
    };
    let Load::Ready(entries) = &screen.list else {
        return vec![];
    };
    let Some(entry) = entries.get(screen.cursor) else {
        return vec![];
    };
    let path = entry.path.clone();
    screen.open = Some(OpenLog {
        file: entry.file.clone(),
        path: path.clone(),
        records: Load::Loading,
        scroll: 0,
    });
    vec![Cmd::ReadMoveLog { path }]
}

/// Moves the list cursor by `delta`, clamped to the lines.
pub(super) fn move_cursor(state: &mut AppState, delta: isize) {
    let Some(screen) = state.log.as_mut() else {
        return;
    };
    let len = match &screen.list {
        Load::Ready(entries) => entries.len(),
        _ => 0,
    };
    screen.cursor = step(screen.cursor, len, delta);
}

/// Moves the scroll of the open log by `delta`, clamped to its records.
pub(super) fn scroll_open(state: &mut AppState, delta: isize) {
    let Some(open) = state.log.as_mut().and_then(|screen| screen.open.as_mut()) else {
        return;
    };
    let len = open.records.ready().map_or(0, Vec::len);
    open.scroll = step(open.scroll, len, delta);
}

/// Moves an index by `delta`, clamped to `0..len`.
fn step(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    let target = current as isize + delta;
    target.clamp(0, len as isize - 1) as usize
}
