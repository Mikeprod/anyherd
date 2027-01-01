use super::*;

use anyherd_core::ObjectId;

use ratatui::{backend::TestBackend, Terminal};

#[test]
pub(super) fn status_line_says_what_m_will_move() {
    let mut state = loaded();
    assert!(draw(&state).contains("m move highlighted to other space"));
    state.selected.insert(ObjectId::new("o1"));
    state.selected.insert(ObjectId::new("o2"));
    assert!(draw(&state).contains("m move 2 selected to other space"));
}

#[test]
pub(super) fn status_line_shows_the_active_profile() {
    let mut state = loaded();
    state.profiles = vec![
        crate::state::ProfileInfo {
            name: "default".to_owned(),
            prod: false,
            usable: true,
            permission: anyherd_core::access::Permission::Unknown,
        },
        crate::state::ProfileInfo {
            name: "prod".to_owned(),
            prod: true,
            usable: true,
            permission: anyherd_core::access::Permission::Unknown,
        },
    ];
    state.active_profile = 1;
    assert!(draw(&state).contains("profile: prod"), "{}", draw(&state));
}

#[test]
pub(super) fn picker_shows_the_profiles_and_the_name_to_type_for_prod() {
    let mut state = loaded();
    state.profiles = vec![
        crate::state::ProfileInfo {
            name: "default".to_owned(),
            prod: false,
            usable: true,
            permission: anyherd_core::access::Permission::Unknown,
        },
        crate::state::ProfileInfo {
            name: "prod".to_owned(),
            prod: true,
            usable: true,
            permission: anyherd_core::access::Permission::Unknown,
        },
    ];
    state.profile_picker = Some(crate::state::ProfilePicker {
        cursor: 1,
        confirm: None,
    });
    let text = draw(&state);
    assert!(text.contains("*default  [prod] PROD"), "{text}");

    state.profile_picker.as_mut().unwrap().confirm = Some("pr".to_owned());
    assert!(
        draw(&state).contains("type prod and press enter to switch: pr"),
        "{}",
        draw(&state)
    );
}

#[test]
pub(super) fn status_line_does_not_offer_move_in_the_bin() {
    let mut state = loaded();
    state.filter = anyherd_core::parse_filter("archived").unwrap();
    state.focus = Pane::Types;
    let text = draw(&state);
    assert!(!text.contains("to other space"), "{text}");
    assert!(text.contains("space leaves the Bin"), "{text}");
}

#[test]
pub(super) fn bin_status_says_space_leaves_only_from_the_types_pane() {
    let mut state = loaded();
    state.filter = anyherd_core::parse_filter("archived").unwrap();
    for focus in [Pane::Objects, Pane::Spaces, Pane::Preview] {
        state.focus = focus;
        let text = draw(&state);
        assert!(!text.contains("space leaves the Bin"), "{focus:?}: {text}");
        assert!(text.contains("object count: 2"), "{focus:?}: {text}");
    }
    state.focus = Pane::Types;
    assert!(draw(&state).contains("space leaves the Bin"));
}

#[test]
pub(super) fn status_line_names_the_active_type_filter() {
    let mut state = loaded();
    state.type_filter = state.types.ready().and_then(|types| types.first()).cloned();
    assert!(draw(&state).contains("type=Task"));
}

#[test]
pub(super) fn status_says_while_more_objects_are_coming() {
    let mut state = loaded();
    state.objects_next = Some(100);
    let text = draw(&state);
    assert!(text.contains("object count: 2 (loading more)"), "{text}");
    state.objects_next = None;
    assert!(!draw(&state).contains("loading more"));
}

#[test]
pub(super) fn status_line_shows_the_object_count_not_the_space_name() {
    let state = loaded();
    let text = draw(&state);
    assert!(text.contains("object count: 2"), "{text}");
    assert!(!text.contains("space=Work"), "{text}");
    assert!(text.contains("?=help"), "{text}");
    assert!(
        !text.contains("ctrl+q"),
        "quit is in the help, not the bar: {text}"
    );
    assert!(!text.contains("?=help q=quit"), "{text}");
}

/// An 80 by 24 screen: the status bar is at the bottom, so its first row is row 22
/// when it has two rows.
fn screen() -> ratatui::layout::Rect {
    ratatui::layout::Rect::new(0, 0, 80, 24)
}

#[test]
pub(super) fn a_click_on_the_move_log_path_opens_the_log() {
    let mut state = AppState::new();
    state.move_log = Some("/logs/run.jsonl".into());
    // The status bar is the actions row (22) and the log row (23).
    let path = |column, row| clicked_path(&state, screen(), column, row);
    // The label "  move log: " is 12 columns, then the path, on its own row.
    assert_eq!(path(12, 23), Some("/logs/run.jsonl".into()));
    assert_eq!(path(26, 23), Some("/logs/run.jsonl".into()));
    assert_eq!(path(11, 23), None, "the label is not the path");
    assert_eq!(path(27, 23), None, "past the end of the path");
    assert_eq!(path(12, 22), None, "the actions row is not a path");
}

#[test]
pub(super) fn a_click_on_the_backup_path_opens_the_backup() {
    let mut state = AppState::new();
    state.move_log = Some("/logs/run.jsonl".into());
    state.move_backup = Some("/backups/run.jsonl".into());
    // The actions row (21), the log row (22) and the backup row (23).
    assert_eq!(
        clicked_path(&state, screen(), 15, 23),
        Some("/backups/run.jsonl".into())
    );
    assert_eq!(
        clicked_path(&state, screen(), 15, 22),
        Some("/logs/run.jsonl".into())
    );
}

#[test]
pub(super) fn the_error_row_above_the_paths_shifts_them_down_one() {
    let mut state = AppState::new();
    state.move_log = Some("/logs/run.jsonl".into());
    state.info = Some("copied 2 objects".into());
    // The actions are on row 21, the info row on 22, and the log on 23.
    assert_eq!(
        clicked_path(&state, screen(), 15, 23),
        Some("/logs/run.jsonl".into())
    );
    assert_eq!(clicked_path(&state, screen(), 15, 22), None);
}

#[test]
pub(super) fn the_backup_is_one_row_that_fits_and_keeps_the_end_of_its_path() {
    let mut state = AppState::new();
    let folder = "x".repeat(60);
    state.move_backup = Some(format!("backups/{folder}-lj6qsa-to-stoaya.jsonl"));
    let rows = message_rows(&state, 50);
    assert_eq!(rows.len(), 1, "the backup takes one row");
    let row: String = rows[0].spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(row.chars().count(), 50, "{row}");
    assert!(row.starts_with('…'), "{row}");
    assert!(row.ends_with("-lj6qsa-to-stoaya.jsonl"), "{row}");
}

#[test]
pub(super) fn the_backup_row_is_short_when_the_path_fits() {
    let mut state = AppState::new();
    state.move_backup = Some("/b.jsonl".into());
    let rows = message_rows(&state, 80);
    let row: String = rows[0].spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(row, "  backup: /b.jsonl");
}

/// The action row of the screen drawn `width` columns wide, without its trailing padding.
fn action_row_at(state: &AppState, width: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, 14)).unwrap();
    terminal.draw(|frame| render(frame, state)).unwrap();
    let screen = terminal.backend().to_string();
    screen
        .lines()
        .find(|line| line.contains("object count"))
        .unwrap_or_default()
        .trim_end_matches(['"', ' '])
        .to_owned()
}

/// On a narrow window the count is the part that must stay: the actions
/// give way to it, not the other way round.
#[test]
pub(super) fn the_count_stays_visible_on_a_narrow_window() {
    let mut state = loaded();
    state.profiles = vec![crate::state::ProfileInfo {
        name: "default".to_owned(),
        prod: false,
        usable: true,
        permission: anyherd_core::access::Permission::Unknown,
    }];
    state.type_filter = state.types.ready().and_then(|types| types.first()).cloned();
    let row = action_row_at(&state, 60);
    assert!(row.contains("object count: 2"), "{row}");
    assert!(row.contains("type=Task"), "{row}");
}

#[test]
pub(super) fn the_actions_are_left_and_the_count_is_at_the_right() {
    let text = draw(&loaded());
    let row = text
        .lines()
        .find(|line| line.contains("object count"))
        .expect("the action row");
    let row = row.trim_end_matches(['"', ' ']);
    assert!(row.starts_with("\" m move highlighted"), "{row}");
    assert!(row.ends_with("object count: 2"), "{row}");
}

#[test]
pub(super) fn a_warning_is_labelled_warning_not_error() {
    let mut state = AppState::new();
    state.warning = Some("read this first".into());
    let text = draw(&state);
    assert!(text.contains(" warning: read this first"), "{text}");
    assert!(!text.contains(" error: "), "{text}");
}

/// The text of the two settings warnings, as the command line builds them.
#[test]
pub(super) fn a_long_settings_warning_is_shown_in_full() {
    let mut state = AppState::new();
    let one = |key: &str, value: &str| {
        format!(
            "[backend] has no {key}, so Anyherd uses the default \"{value}\". To set it, add this \
             line under [backend] in C:\\Users\\someone\\.config\\anyherd\\config.toml: \
             {key} = \"{value}\""
        )
    };
    let warning = [one("kind", "http"), one("api_version", "2025-11-08")].join(" ");
    state.warning = Some(warning.clone());
    let mut terminal = Terminal::new(TestBackend::new(40, 24)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let buffer = terminal.backend().buffer();
    let screen: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
    assert!(
        screen.contains(&format!(" warning: {warning}")),
        "{}",
        terminal.backend()
    );
}

#[test]
pub(super) fn a_long_notice_is_shown_in_full_across_rows() {
    let mut state = AppState::new();
    let notice = "could not write the property because the target object refused the value and the move log keeps the details";
    state.notice = Some(notice.into());
    let mut terminal = Terminal::new(TestBackend::new(60, 14)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    let rows: Vec<&str> = screen.lines().collect();
    let start = rows
        .iter()
        .position(|row| row.contains(" error: "))
        .expect("the notice starts on a status row");
    let shown: String = rows[start..]
        .iter()
        .map(|row| row.trim_end_matches(['"', ' ']))
        .collect();
    assert!(
        shown.contains("refused the value and the move log keeps the details"),
        "{screen}"
    );
}

#[test]
pub(super) fn the_copy_hint_asks_for_the_action_before_the_count() {
    use crate::copy_flow::CopyAction;
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};
    use anyherd_core::{ObjectId, SpaceId};

    let mut graph = Graph::new();
    graph.insert(Node {
        id: ObjectId::new("a"),
        space: SpaceId::new("src"),
        name: "a".into(),
        type_key: "task".into(),
        refs: vec![],
    });
    let request = Request {
        roots: vec![ObjectId::new("a")],
        target: SpaceId::new("dst"),
    };
    let mut state = AppState::new();
    state.review = Some(crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap());
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    let hint = crate::render::status::modal_hint(&state).unwrap();
    assert!(hint.contains("m move and bin"), "{hint}");
    assert!(!hint.contains("type 1 and press enter"), "{hint}");

    state.copy.as_mut().unwrap().action = Some(CopyAction::Copy);
    let hint = crate::render::status::modal_hint(&state).unwrap();
    assert!(hint.contains("type 1 to copy and press enter"), "{hint}");

    state.copy.as_mut().unwrap().action = Some(CopyAction::MoveForGood);
    let hint = crate::render::status::modal_hint(&state).unwrap();
    assert!(
        hint.contains("type 1 to move for good and press enter"),
        "{hint}"
    );
}
