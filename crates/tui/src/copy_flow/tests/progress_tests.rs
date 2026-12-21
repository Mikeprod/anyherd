use super::*;

use anyterm_core::SpaceId;

use anyterm_move::Report;

use crossterm::event::KeyCode;

use crate::state::AppState;

pub(super) fn running_state() -> AppState {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    on_key(&mut state, press(KeyCode::Enter));
    state
}

#[test]
pub(super) fn a_progress_message_sets_the_count_while_the_run_is_in_flight() {
    let mut state = running_state();
    assert_eq!(state.copy.as_ref().unwrap().done, 0);
    on_progress(&mut state, SpaceId::new("dst"), 1, 1);
    let screen = state.copy.as_ref().unwrap();
    assert_eq!(screen.done, 1);
    assert_eq!(screen.stage, CopyStage::Running);
}

#[test]
pub(super) fn a_progress_message_is_ignored_for_another_target_or_another_total() {
    let mut state = running_state();
    on_progress(&mut state, SpaceId::new("other"), 1, 1);
    on_progress(&mut state, SpaceId::new("dst"), 1, 5);
    assert_eq!(state.copy.as_ref().unwrap().done, 0);
}

#[test]
pub(super) fn a_progress_message_is_ignored_when_the_screen_is_closed_or_not_running() {
    let mut closed = running_state();
    closed.copy = None;
    on_progress(&mut closed, SpaceId::new("dst"), 1, 1);
    assert!(closed.copy.is_none());

    let mut ready = state_with_review();
    on_progress(&mut ready, SpaceId::new("dst"), 1, 1);
    assert_eq!(ready.copy.as_ref().unwrap().done, 0);
}

#[test]
pub(super) fn the_progress_text_is_the_one_place_for_the_wording() {
    assert_eq!(progress_text(2, 5), "Copied 2 of 5 objects");
}

#[test]
pub(super) fn a_result_for_another_target_is_ignored() {
    let mut state = state_with_review();
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    on_key(&mut state, press(KeyCode::Enter));
    let report = Report::default();
    on_finished(&mut state, SpaceId::new("other"), String::new(), Ok(report));
    assert!(state.copy.is_some());
}

fn report_with_deleted(deleted: Vec<anyterm_core::ObjectId>) -> Report {
    Report {
        backup: None,
        copied: 1,
        reused: 0,
        adopted: 0,
        links_rewritten: 0,
        links_dropped: 0,
        copies: Default::default(),
        deleted,
        kept: Vec::new(),
    }
}

#[test]
pub(super) fn a_finished_run_that_removed_originals_asks_for_a_reload() {
    let mut state = running_state();
    let removed = on_finished(
        &mut state,
        SpaceId::new("dst"),
        "/log.jsonl".into(),
        Ok(report_with_deleted(vec![anyterm_core::ObjectId::new("a")])),
    );
    assert!(removed, "the source list has lost an object");
}

#[test]
pub(super) fn a_finished_copy_that_removed_nothing_asks_for_no_reload() {
    let mut state = running_state();
    let removed = on_finished(
        &mut state,
        SpaceId::new("dst"),
        "/log.jsonl".into(),
        Ok(report_with_deleted(Vec::new())),
    );
    assert!(!removed);
}

#[test]
pub(super) fn a_refused_run_with_no_log_shows_no_move_log() {
    let mut state = running_state();
    on_finished(
        &mut state,
        SpaceId::new("dst"),
        String::new(),
        Err("the move stopped".into()),
    );
    assert!(state.move_log.is_none(), "no log was left to show");
    assert!(state.notice.is_some());
}

#[test]
pub(super) fn a_stale_finish_asks_for_no_reload() {
    let mut state = AppState::new();
    let removed = on_finished(
        &mut state,
        SpaceId::new("dst"),
        "/log.jsonl".into(),
        Ok(report_with_deleted(vec![anyterm_core::ObjectId::new("a")])),
    );
    assert!(!removed, "no run was in flight");
}

#[test]
pub(super) fn the_source_list_is_reloaded_through_update_when_a_permanent_move_finishes() {
    use crate::update::{update, Cmd, Msg};
    let mut state = running_state();
    update(
        &mut state,
        Msg::SpacesLoaded(Ok(vec![anyterm_core::Space {
            id: SpaceId::new("src"),
            name: "Work".into(),
        }])),
    );
    let cmds = update(
        &mut state,
        Msg::CopyFinished {
            target: SpaceId::new("dst"),
            log: "/log.jsonl".into(),
            result: Ok(report_with_deleted(vec![anyterm_core::ObjectId::new("a")])),
        },
    );
    assert!(
        cmds.iter()
            .any(|cmd| matches!(cmd, Cmd::LoadObjects { space, .. } if space.as_str() == "src")),
        "the source list reloads: {cmds:?}"
    );
}

/// The source space, as the list sees it once its spaces have loaded.
fn work_space() -> anyterm_core::Space {
    anyterm_core::Space {
        id: SpaceId::new("src"),
        name: "Work".into(),
    }
}

fn file_type() -> anyterm_core::ObjectType {
    anyterm_core::ObjectType {
        key: "file".into(),
        name: "File".into(),
    }
}

/// A file in the source space.
fn file_summary(id: &str) -> anyterm_core::ObjectSummary {
    anyterm_core::ObjectSummary {
        id: anyterm_core::ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "file".into(),
        template_for: None,
        template_default: false,
    }
}

#[test]
pub(super) fn a_filtered_list_drops_the_moved_file_after_the_reload_page_arrives() {
    use crate::update::{update, Cmd, Msg};
    let mut state = running_state();
    update(&mut state, Msg::SpacesLoaded(Ok(vec![work_space()])));
    state.type_filter = Some(file_type());
    state.objects = crate::state::Load::Ready(vec![file_summary("moved"), file_summary("kept")]);
    let cmds = update(
        &mut state,
        Msg::CopyFinished {
            target: SpaceId::new("dst"),
            log: "/log.jsonl".into(),
            result: Ok(report_with_deleted(vec![anyterm_core::ObjectId::new(
                "moved",
            )])),
        },
    );
    let Some(Cmd::LoadObjects {
        space,
        type_key,
        generation,
        offset,
    }) = cmds.into_iter().next()
    else {
        panic!("the reload is the first command");
    };
    assert_eq!(space, SpaceId::new("src"));
    assert_eq!(type_key.as_deref(), Some("file"));
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space,
            type_key,
            generation,
            offset,
            result: Ok(anyterm_backend::ObjectPage {
                items: vec![file_summary("kept")],
                next: None,
            }),
        },
    );
    let names: Vec<_> = state
        .objects
        .ready()
        .unwrap()
        .iter()
        .map(|o| o.id.to_string())
        .collect();
    assert_eq!(names, ["kept"], "the moved file is gone from the list");
}

/// A file-filtered list with `moved` and `kept`, after a permanent move of `moved`.
fn finished_move_of_a_filtered_file() -> (crate::state::AppState, anyterm_core::ObjectSummary) {
    use crate::update::{update, Msg};
    let mut state = running_state();
    update(
        &mut state,
        Msg::SpacesLoaded(Ok(vec![anyterm_core::Space {
            id: SpaceId::new("src"),
            name: "Work".into(),
        }])),
    );
    state.type_filter = Some(anyterm_core::ObjectType {
        key: "file".into(),
        name: "File".into(),
    });
    let object = |id: &str| anyterm_core::ObjectSummary {
        id: anyterm_core::ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "file".into(),
        template_for: None,
        template_default: false,
    };
    state.objects = crate::state::Load::Ready(vec![object("moved"), object("kept")]);
    update(
        &mut state,
        Msg::CopyFinished {
            target: SpaceId::new("dst"),
            log: "/log.jsonl".into(),
            result: Ok(report_with_deleted(vec![anyterm_core::ObjectId::new(
                "moved",
            )])),
        },
    );
    (state, object("moved"))
}

fn listed_names(state: &crate::state::AppState) -> Vec<String> {
    state
        .objects
        .ready()
        .map(|objects| objects.iter().map(|o| o.id.to_string()).collect())
        .unwrap_or_default()
}

#[test]
pub(super) fn a_permanently_moved_object_is_not_listed_once_the_move_finishes() {
    // The list is reloading at this point, so nothing is listed yet. What matters
    // is that the moved object is not.
    let (state, _) = finished_move_of_a_filtered_file();
    assert!(!listed_names(&state).contains(&"moved".to_string()));
}

#[test]
pub(super) fn a_reload_that_still_lists_the_moved_object_keeps_it_hidden() {
    use crate::update::{update, Msg};
    let (mut state, moved) = finished_move_of_a_filtered_file();
    // The reload the move asked for is the stale one: the API still lists `moved`.
    let generation = state.objects_generation;
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("src"),
            type_key: Some("file".into()),
            generation,
            offset: 0,
            result: Ok(anyterm_backend::ObjectPage {
                items: vec![
                    moved.clone(),
                    anyterm_core::ObjectSummary {
                        id: anyterm_core::ObjectId::new("kept"),
                        ..moved.clone()
                    },
                ],
                next: None,
            }),
        },
    );
    assert_eq!(listed_names(&state), ["kept"]);
    assert!(state
        .removed_objects
        .contains(&anyterm_core::ObjectId::new("moved")));
}

#[test]
pub(super) fn a_complete_reload_without_the_moved_object_forgets_it() {
    use crate::update::{update, Msg};
    let (mut state, moved) = finished_move_of_a_filtered_file();
    let generation = state.objects_generation;
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("src"),
            type_key: Some("file".into()),
            generation,
            offset: 0,
            result: Ok(anyterm_backend::ObjectPage {
                items: vec![anyterm_core::ObjectSummary {
                    id: anyterm_core::ObjectId::new("kept"),
                    ..moved
                }],
                next: None,
            }),
        },
    );
    assert_eq!(listed_names(&state), ["kept"]);
    assert!(
        state.removed_objects.is_empty(),
        "the API no longer lists it"
    );
}
