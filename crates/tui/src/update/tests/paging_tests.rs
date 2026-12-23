use super::*;

use anyherd_backend::ObjectPage;
use anyherd_core::SpaceId;

fn page(items: Vec<ObjectSummary>, next: Option<usize>) -> ObjectPage {
    ObjectPage { items, next }
}

/// A reply for the first page of the list asked with `generation`.
fn first_page(state: &mut AppState, generation: u64, page: ObjectPage) -> Vec<Cmd> {
    update(
        state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation,
            offset: 0,
            result: Ok(page),
        },
    )
}

/// A reply for a later page, at `offset`.
fn later_page(
    state: &mut AppState,
    generation: u64,
    offset: usize,
    result: Result<ObjectPage, String>,
) -> Vec<Cmd> {
    update(
        state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation,
            offset,
            result,
        },
    )
}

fn names(state: &AppState) -> Vec<String> {
    state
        .visible_objects()
        .iter()
        .map(|object| object.name.clone())
        .collect()
}

#[test]
pub(super) fn the_first_page_shows_and_asks_for_the_next_offset() {
    let mut state = with_spaces();
    let generation = state.objects_generation;
    let cmds = first_page(
        &mut state,
        generation,
        page(vec![object("o1", "s1", "Roadmap")], Some(1)),
    );
    assert_eq!(names(&state), ["Roadmap"]);
    assert_eq!(state.objects_next, Some(1));
    assert!(cmds.contains(&Cmd::LoadObjects {
        space: SpaceId::new("s1"),
        type_key: None,
        generation,
        offset: 1,
    }));
}

#[test]
pub(super) fn later_pages_append_until_the_list_is_complete() {
    let mut state = with_spaces();
    let generation = state.objects_generation;
    first_page(
        &mut state,
        generation,
        page(vec![object("o1", "s1", "Roadmap")], Some(1)),
    );
    let cmds = later_page(
        &mut state,
        generation,
        1,
        Ok(page(vec![object("o2", "s1", "Groceries")], None)),
    );
    assert_eq!(names(&state), ["Roadmap", "Groceries"]);
    assert_eq!(state.objects_next, None);
    assert!(!cmds
        .iter()
        .any(|cmd| matches!(cmd, Cmd::LoadObjects { .. })));
}

#[test]
pub(super) fn an_object_a_later_page_repeats_is_listed_once() {
    // The last page adds the unlisted types (a collection, say) from a search that
    // also finds an object an earlier page already listed.
    let mut state = with_spaces();
    let generation = state.objects_generation;
    first_page(
        &mut state,
        generation,
        page(vec![object("o1", "s1", "Roadmap")], Some(1)),
    );
    later_page(
        &mut state,
        generation,
        1,
        Ok(page(
            vec![
                object("o1", "s1", "Roadmap"),
                object("o2", "s1", "Groceries"),
            ],
            None,
        )),
    );
    assert_eq!(names(&state), ["Roadmap", "Groceries"]);
}

#[test]
pub(super) fn the_names_of_appended_objects_are_loaded_as_labels() {
    let mut state = with_spaces();
    let generation = state.objects_generation;
    first_page(
        &mut state,
        generation,
        page(vec![object("o1", "s1", "Roadmap")], Some(1)),
    );
    let cmds = later_page(
        &mut state,
        generation,
        1,
        Ok(page(vec![object("n1", "s1", "")], None)),
    );
    assert!(cmds.contains(&Cmd::LoadLabels {
        space: SpaceId::new("s1"),
        ids: vec![ObjectId::new("n1")],
    }));
}

#[test]
pub(super) fn a_page_of_an_earlier_list_is_dropped() {
    let mut state = with_types();
    let old = state.objects_generation;
    // A type filter starts a new list, so the first list's pages are now stale.
    apply_filter(&mut state, "type:note");
    assert!(state.objects_generation > old);
    let cmds = first_page(
        &mut state,
        old,
        page(vec![object("x", "s1", "Old")], Some(1)),
    );
    assert!(cmds.is_empty());
    assert_eq!(state.objects, Load::Loading);
    assert_eq!(state.objects_next, None);
}

#[test]
pub(super) fn a_failed_later_page_keeps_the_rows_and_stops_there() {
    let mut state = with_spaces();
    let generation = state.objects_generation;
    first_page(
        &mut state,
        generation,
        page(vec![object("o1", "s1", "Roadmap")], Some(1)),
    );
    let cmds = later_page(&mut state, generation, 1, Err("timeout".into()));
    assert_eq!(names(&state), ["Roadmap"]);
    assert_eq!(state.objects_next, None);
    assert!(cmds.is_empty());
    assert_eq!(
        state.notice.as_deref(),
        Some("the rest of the objects did not load: timeout")
    );
}

#[test]
pub(super) fn select_all_waits_until_the_list_is_complete() {
    let mut state = with_spaces();
    state.focus = Pane::Objects;
    let generation = state.objects_generation;
    first_page(
        &mut state,
        generation,
        page(vec![object("o1", "s1", "Roadmap")], Some(1)),
    );
    update(&mut state, press(KeyCode::Char('a')));
    assert!(state.selected.is_empty());
    assert!(state.notice.as_deref().unwrap().contains("still loading"));

    later_page(
        &mut state,
        generation,
        1,
        Ok(page(vec![object("o2", "s1", "Groceries")], None)),
    );
    update(&mut state, press(KeyCode::Char('a')));
    assert_eq!(state.selected.len(), 2);
}
