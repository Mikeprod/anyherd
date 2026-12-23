use super::*;

use anyherd_core::{ObjectSummary, Space};
use anyherd_move::log::Record;
use crossterm::event::{KeyEvent, KeyModifiers};

use crate::state::Pane;
use crate::update::{update, Msg};

pub(crate) mod fake;

use fake::Fake;

fn press(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn object(id: &str, name: &str) -> ObjectSummary {
    ObjectSummary {
        id: ObjectId::new(id),
        space: SpaceId::new("s1"),
        name: name.into(),
        type_key: "task".into(),
        template_for: None,
        template_default: false,
    }
}

fn s1() -> SpaceId {
    SpaceId::new("s1")
}

fn target(id: &str, name: &str) -> (ObjectId, String) {
    (ObjectId::new(id), name.into())
}

/// Space s1 with its Bin open, holding `objects`. The ids in `selected` are selected.
fn bin_with(objects: Vec<ObjectSummary>, selected: &[&str]) -> AppState {
    let mut state = AppState::new();
    update(
        &mut state,
        Msg::SpacesLoaded(Ok(vec![Space {
            id: s1(),
            name: "Work".into(),
        }])),
    );
    state.focus = Pane::Types;
    state.selected_type = 0;
    update(&mut state, press(KeyCode::Char(' ')));
    update(
        &mut state,
        Msg::BinLoaded {
            space: s1(),
            result: Ok(objects),
        },
    );
    state.focus = Pane::Objects;
    for id in selected {
        state.selected.insert(ObjectId::new(*id));
    }
    state
}

fn two_selected() -> AppState {
    bin_with(
        vec![object("b1", "Old note"), object("b2", "")],
        &["b1", "b2"],
    )
}

fn type_digits(state: &mut AppState, digits: &str) {
    for ch in digits.chars() {
        update(state, press(KeyCode::Char(ch)));
    }
}

#[test]
fn r_outside_the_bin_only_says_how_to_get_there() {
    let mut state = AppState::new();
    let cmds = update(&mut state, press(KeyCode::Char('R')));
    assert!(cmds.is_empty());
    assert!(state.bin.is_none());
    assert!(state
        .notice
        .as_deref()
        .is_some_and(|n| n.contains("open the Bin")));
}

#[test]
fn restore_with_nothing_selected_acts_on_the_highlighted_object() {
    let mut state = bin_with(vec![object("b1", "Old note")], &[]);
    update(&mut state, press(KeyCode::Char('R')));
    let action = state.bin.as_ref().expect("the preview opens");
    assert_eq!(action.targets, vec![target("b1", "Old note")]);
}

#[test]
fn restore_with_nothing_selected_and_nothing_highlighted_says_so() {
    let mut state = bin_with(Vec::new(), &[]);
    update(&mut state, press(KeyCode::Char('R')));
    assert!(state.bin.is_none());
    assert!(state
        .notice
        .as_deref()
        .is_some_and(|n| n.contains("select objects")));
}

#[test]
fn a_selection_wins_over_the_highlighted_object() {
    let mut state = bin_with(
        vec![object("b1", "Old note"), object("b2", "Other")],
        &["b2"],
    );
    update(&mut state, press(KeyCode::Char('R')));
    let action = state.bin.as_ref().expect("the preview opens");
    assert_eq!(action.targets, vec![target("b2", "Other")]);
}

#[test]
fn restore_opens_a_preview_with_the_names_and_untitled_for_nameless_objects() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('R')));
    let action = state.bin.as_ref().expect("the preview is open");
    assert_eq!(action.op, BinOp::Restore);
    assert_eq!(
        action.targets,
        vec![target("b1", "Old note"), target("b2", UNTITLED)]
    );
    let lines = preview_lines(action);
    assert!(lines[0].contains("Restore 2 objects"), "{lines:?}");
    assert!(lines.iter().any(|line| line.contains("Old note")));
    assert!(lines.iter().any(|line| line.contains(UNTITLED)));
}

#[test]
fn a_wrong_count_is_refused_and_nothing_is_sent() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('R')));
    type_digits(&mut state, "1");
    let cmds = update(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty(), "{cmds:?}");
    let action = state.bin.as_ref().unwrap();
    assert!(!action.running);
    assert_eq!(
        action.error.as_deref(),
        Some("type 2 and press enter to restore")
    );
}

#[test]
fn the_right_count_sends_the_restore_and_esc_no_longer_closes() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('R')));
    type_digits(&mut state, "2");
    let cmds = update(&mut state, press(KeyCode::Enter));
    assert_eq!(
        cmds,
        vec![Cmd::RestoreObjects {
            space: s1(),
            targets: vec![target("b1", "Old note"), target("b2", UNTITLED)],
        }]
    );
    assert!(state.bin.as_ref().unwrap().running);
    update(&mut state, press(KeyCode::Esc));
    assert!(
        state.bin.is_some(),
        "the run cannot be cancelled once started"
    );
}

#[test]
fn esc_closes_the_preview_before_the_run() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('R')));
    let cmds = update(&mut state, press(KeyCode::Esc));
    assert!(cmds.is_empty());
    assert!(state.bin.is_none());
}

#[test]
fn d_sends_the_delete_only_after_the_typed_count() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('D')));
    type_digits(&mut state, "1");
    assert!(update(&mut state, press(KeyCode::Enter)).is_empty());
    update(&mut state, press(KeyCode::Backspace));
    type_digits(&mut state, "2");
    let cmds = update(&mut state, press(KeyCode::Enter));
    assert!(
        matches!(cmds.as_slice(), [Cmd::DeleteForGood { .. }]),
        "{cmds:?}"
    );
}

#[test]
fn a_delete_reply_shows_the_backup_path_on_the_status_line() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('D')));
    let report = DeleteReport {
        done: vec![ObjectId::new("b1")],
        backup: Some("/data/anyherd/backups/1-s1-bin-delete.jsonl".into()),
        ..DeleteReport::default()
    };
    update(
        &mut state,
        Msg::DeleteFinished {
            space: s1(),
            report,
        },
    );
    assert_eq!(
        state.move_backup.as_deref(),
        Some("/data/anyherd/backups/1-s1-bin-delete.jsonl")
    );
    assert_eq!(state.move_log, None);
}

#[test]
fn a_restore_reply_closes_the_modal_clears_the_selection_and_reloads_the_bin() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('R')));
    let report = RestoreReport {
        done: vec![ObjectId::new("b1"), ObjectId::new("b2")],
        stopped: None,
        log: None,
    };
    let cmds = update(
        &mut state,
        Msg::RestoreFinished {
            space: s1(),
            report,
        },
    );
    assert!(state.bin.is_none());
    assert!(state.selected.is_empty());
    assert_eq!(cmds, vec![Cmd::LoadBin { space: s1() }]);
    assert_eq!(state.info.as_deref(), Some("restored 2 objects"));
}

#[test]
fn a_delete_reply_names_each_object_the_key_cannot_delete() {
    let mut state = two_selected();
    update(&mut state, press(KeyCode::Char('D')));
    let report = DeleteReport {
        done: vec![ObjectId::new("b2")],
        created_in_app: vec!["Roadmap".into()],
        stopped: None,
        backup: None,
    };
    update(
        &mut state,
        Msg::DeleteFinished {
            space: s1(),
            report,
        },
    );
    assert!(state.bin.is_none());
    assert_eq!(
        state.notice.as_deref(),
        Some("Roadmap was created in the app; delete it in the app")
    );
    assert_eq!(state.info.as_deref(), Some("deleted 1 object for good"));
}

#[tokio::test]
async fn a_permanent_delete_is_refused_before_any_call_when_the_backup_fails() {
    // The fake cannot read objects, so the backup fails before it writes anything.
    let fake = Fake::default();
    let targets = vec![target("b1", "Old note")];
    let report = delete_for_good(&fake, &s1(), &targets).await;
    let stopped = report.stopped.as_deref().unwrap_or_default();
    assert!(stopped.contains("nothing was deleted"), "{stopped}");
    assert!(report.done.is_empty());
    assert!(fake.calls().is_empty(), "{:?}", fake.calls());
}

#[tokio::test]
async fn the_delete_loop_names_an_object_it_cannot_delete_and_goes_on() {
    let fake = Fake {
        not_created: vec!["b1".into()],
        ..Fake::default()
    };
    let targets = vec![target("b1", "Roadmap"), target("b2", "Groceries")];
    let report = perform::delete_each(&fake, &s1(), &targets).await;
    assert_eq!(report.created_in_app, vec!["Roadmap".to_owned()]);
    assert_eq!(report.done, vec![ObjectId::new("b2")]);
    assert_eq!(report.stopped, None);
    assert_eq!(
        fake.calls(),
        vec!["delete b1 permanent=true", "delete b2 permanent=true"]
    );
}

#[tokio::test]
async fn a_plain_failure_stops_the_delete_loop() {
    let fake = Fake {
        fail: vec!["b1".into()],
        ..Fake::default()
    };
    let targets = vec![target("b1", "Roadmap"), target("b2", "Groceries")];
    let report = perform::delete_each(&fake, &s1(), &targets).await;
    assert!(report.done.is_empty());
    assert!(report
        .stopped
        .as_deref()
        .is_some_and(|s| s.contains("Roadmap")));
    assert_eq!(fake.calls(), vec!["delete b1 permanent=true"]);
}

/// A folder under the system temp directory, unique to this test, so the restore
/// log never lands in the user's data folder.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "anyherd-restore-test-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test]
async fn a_restore_stops_at_the_first_failure() {
    let fake = Fake {
        fail: vec!["b1".into()],
        ..Fake::default()
    };
    let dir = scratch("first-failure");
    let targets = vec![target("b1", "Old note"), target("b2", "Groceries")];
    let report = restore_into(&fake, &s1(), &targets, &dir, 7).await;
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report.done.is_empty());
    assert!(report
        .stopped
        .as_deref()
        .is_some_and(|s| s.contains("Old note")));
    assert_eq!(fake.calls(), vec!["restore b1"]);
}

#[tokio::test]
async fn a_restore_writes_a_log_of_each_object_and_where_it_stopped() {
    let fake = Fake {
        fail: vec!["b2".into()],
        ..Fake::default()
    };
    let dir = scratch("log-records");
    let targets = vec![
        target("b1", "Old note"),
        target("b2", "Groceries"),
        target("b3", "Later"),
    ];
    let report = restore_into(&fake, &s1(), &targets, &dir, 7).await;
    let log_path = report.log.clone().expect("the report names its log");
    assert_eq!(
        log_path,
        dir.join("anyherd").join("moves").join("7-s1-restore.jsonl")
    );
    let text = std::fs::read_to_string(&log_path).unwrap();
    let records = anyherd_move::parse(&text).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(
        records,
        vec![
            Record::RestoreStart {
                started: 7,
                space: "s1".into(),
                ids: vec!["b1".into(), "b2".into(), "b3".into()],
            },
            Record::Restored {
                id: "b1".into(),
                name: "Old note".into(),
            },
            Record::RestoreStopped {
                id: "b2".into(),
                name: "Groceries".into(),
                detail: "backend configuration: restore refused".into(),
            },
        ]
    );
}

#[tokio::test]
async fn a_restore_does_not_run_when_its_log_cannot_be_written() {
    let fake = Fake::default();
    let dir = scratch("log-refused");
    // A file where the data folder should be: the log folder cannot be created.
    let blocker = dir.join("data");
    std::fs::write(&blocker, "not a folder").unwrap();
    let targets = vec![target("b1", "Old note")];
    let report = restore_into(&fake, &s1(), &targets, &blocker, 7).await;
    let _ = std::fs::remove_dir_all(&dir);
    assert!(report.done.is_empty());
    assert!(report.log.is_none());
    assert!(report
        .stopped
        .as_deref()
        .is_some_and(|s| s.contains("nothing was restored")));
    assert!(fake.calls().is_empty());
}

#[test]
fn the_preview_lists_at_most_ten_names() {
    let action = BinAction {
        op: BinOp::Restore,
        space: s1(),
        targets: (0..12)
            .map(|i| target(&format!("b{i}"), &format!("n{i}")))
            .collect(),
        typed: String::new(),
        error: None,
        running: false,
    };
    let lines = preview_lines(&action);
    assert!(
        lines.iter().any(|line| line == "  ... and 2 more"),
        "{lines:?}"
    );
}
