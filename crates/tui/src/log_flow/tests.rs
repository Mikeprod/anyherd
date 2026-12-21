use super::*;

use anyterm_move::log::Record;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::state::Pane;
use crate::update::{update, Msg};

fn press(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn entry(file: &str, started: u64) -> LogEntry {
    LogEntry {
        file: file.into(),
        path: PathBuf::from(format!("/moves/{file}")),
        summary: Ok(LogSummary {
            started,
            source: "s1".into(),
            target: Some("s2".into()),
            records: 2,
        }),
    }
}

fn records(count: usize) -> Vec<Record> {
    (0..count)
        .map(|index| Record::Delete {
            id: format!("o{index}"),
            permanent: false,
        })
        .collect()
}

/// The main list with the log screen open and the two logs listed, newest first.
fn listed() -> AppState {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('L')));
    update(
        &mut state,
        Msg::MoveLogsLoaded(Ok(vec![entry("20-a.jsonl", 20), entry("10-b.jsonl", 10)])),
    );
    state
}

/// The first log opened from `listed`, with its records read.
fn opened(count: usize) -> AppState {
    let mut state = listed();
    update(&mut state, press(KeyCode::Enter));
    update(
        &mut state,
        Msg::MoveLogRead {
            path: PathBuf::from("/moves/20-a.jsonl"),
            result: Ok(records(count)),
        },
    );
    state
}

fn scroll(state: &AppState) -> usize {
    state
        .log
        .as_ref()
        .and_then(|screen| screen.open.as_ref())
        .map_or(usize::MAX, |open| open.scroll)
}

#[test]
fn l_opens_the_screen_and_asks_for_the_logs() {
    let mut state = AppState::new();
    let cmds = update(&mut state, press(KeyCode::Char('L')));
    assert_eq!(cmds, vec![Cmd::LoadMoveLogs]);
    let screen = state.log.as_ref().expect("the screen is open");
    assert_eq!(screen.list, Load::Loading);
    assert!(screen.open.is_none());
}

#[test]
fn the_listed_logs_fill_the_list() {
    let state = listed();
    let screen = state.log.as_ref().unwrap();
    assert_eq!(screen.list.ready().map(Vec::len), Some(2));
    assert_eq!(screen.cursor, 0);
}

#[test]
fn a_failed_listing_is_kept_for_the_screen() {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('L')));
    update(
        &mut state,
        Msg::MoveLogsLoaded(Err("permission denied".into())),
    );
    assert_eq!(
        state.log.as_ref().unwrap().list,
        Load::Failed("permission denied".into())
    );
}

#[test]
fn j_and_k_move_the_list_cursor_and_stop_at_the_ends() {
    let mut state = listed();
    update(&mut state, press(KeyCode::Char('k')));
    assert_eq!(state.log.as_ref().unwrap().cursor, 0);
    update(&mut state, press(KeyCode::Char('j')));
    update(&mut state, press(KeyCode::Char('j')));
    update(&mut state, press(KeyCode::Down));
    assert_eq!(state.log.as_ref().unwrap().cursor, 1);
}

#[test]
fn enter_opens_the_selected_log_and_reads_it() {
    let mut state = listed();
    update(&mut state, press(KeyCode::Char('j')));
    let cmds = update(&mut state, press(KeyCode::Enter));
    let path = PathBuf::from("/moves/10-b.jsonl");
    assert_eq!(cmds, vec![Cmd::ReadMoveLog { path: path.clone() }]);
    let open = state.log.as_ref().unwrap().open.as_ref().unwrap();
    assert_eq!(open.file, "10-b.jsonl");
    assert_eq!(open.records, Load::Loading);
}

#[test]
fn enter_on_an_empty_list_does_nothing() {
    let mut state = AppState::new();
    update(&mut state, press(KeyCode::Char('L')));
    update(&mut state, Msg::MoveLogsLoaded(Ok(vec![])));
    let cmds = update(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty());
    assert!(state.log.as_ref().unwrap().open.is_none());
}

#[test]
fn the_records_arrive_for_the_open_log() {
    let state = opened(3);
    let open = state.log.as_ref().unwrap().open.as_ref().unwrap();
    assert_eq!(open.records.ready().map(Vec::len), Some(3));
}

#[test]
fn a_read_for_another_log_is_ignored() {
    let mut state = listed();
    update(&mut state, press(KeyCode::Enter));
    update(
        &mut state,
        Msg::MoveLogRead {
            path: PathBuf::from("/moves/old.jsonl"),
            result: Ok(records(5)),
        },
    );
    let open = state.log.as_ref().unwrap().open.as_ref().unwrap();
    assert_eq!(open.records, Load::Loading);
}

#[test]
fn a_log_that_cannot_be_parsed_shows_its_error() {
    let mut state = listed();
    update(&mut state, press(KeyCode::Enter));
    update(
        &mut state,
        Msg::MoveLogRead {
            path: PathBuf::from("/moves/20-a.jsonl"),
            result: Err("move log line 2 is not a record".into()),
        },
    );
    let open = state.log.as_ref().unwrap().open.as_ref().unwrap();
    assert_eq!(
        open.records,
        Load::Failed("move log line 2 is not a record".into())
    );
}

#[test]
fn j_and_k_scroll_the_open_log_and_stop_at_the_ends() {
    let mut state = opened(3);
    update(&mut state, press(KeyCode::Char('k')));
    assert_eq!(scroll(&state), 0);
    update(&mut state, press(KeyCode::Char('j')));
    update(&mut state, press(KeyCode::Char('j')));
    update(&mut state, press(KeyCode::Char('j')));
    assert_eq!(scroll(&state), 2);
}

#[test]
fn esc_goes_back_to_the_list_and_a_second_esc_closes_the_screen() {
    let mut state = opened(3);
    update(&mut state, press(KeyCode::Esc));
    let screen = state.log.as_ref().expect("the list is still open");
    assert!(screen.open.is_none());
    assert_eq!(screen.list.ready().map(Vec::len), Some(2));
    update(&mut state, press(KeyCode::Esc));
    assert!(state.log.is_none());
}

#[test]
fn while_the_screen_is_open_other_keys_do_not_reach_the_main_list() {
    let mut state = listed();
    update(&mut state, press(KeyCode::Tab));
    update(&mut state, press(KeyCode::Char('q')));
    update(&mut state, press(KeyCode::Char('m')));
    update(&mut state, press(KeyCode::Char('L')));
    assert_eq!(state.focus, Pane::Spaces);
    assert!(!state.quit);
    assert!(state.move_target.is_none());
    assert!(state.log.is_some());
}

#[test]
fn a_reply_after_the_screen_closed_is_ignored() {
    let mut state = AppState::new();
    update(
        &mut state,
        Msg::MoveLogsLoaded(Ok(vec![entry("20-a.jsonl", 20)])),
    );
    assert!(state.log.is_none());
}
