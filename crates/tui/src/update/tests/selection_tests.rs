use super::*;

use anyherd_core::{ObjectId, SpaceId};

use crossterm::event::KeyCode;

use crate::state::Pane;

#[test]
pub(super) fn space_in_objects_selects_and_does_not_filter() {
    let mut state = with_types();
    state.focus = Pane::Objects;
    let cmds = update(&mut state, press(KeyCode::Char(' ')));
    assert!(cmds.is_empty());
    assert_eq!(state.type_filter, None);
}

#[test]
pub(super) fn space_toggles_the_selection_of_the_current_object() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char(' ')));
    assert!(state.selected.contains(&ObjectId::new("o1")));
    update(&mut state, press(KeyCode::Char(' ')));
    assert!(state.selected.is_empty());
}

#[test]
pub(super) fn a_selects_every_visible_object_and_capital_a_clears_them() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('a')));
    assert_eq!(state.selected.len(), 2);
    update(&mut state, press(KeyCode::Char('A')));
    assert!(state.selected.is_empty());
}

#[test]
pub(super) fn select_all_takes_only_the_visible_objects() {
    let mut state = with_objects();
    apply_filter(&mut state, "name:road");
    update(&mut state, press(KeyCode::Char('a')));
    assert_eq!(state.selected, [ObjectId::new("o1")].into_iter().collect());
}

#[test]
pub(super) fn a_filter_drops_selected_objects_it_hides() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('a')));
    apply_filter(&mut state, "name:road");
    assert_eq!(state.selected, [ObjectId::new("o1")].into_iter().collect());
}

#[test]
pub(super) fn reloaded_objects_keep_only_the_selection_still_listed() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('a')));
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o1", "s1", "Roadmap")])),
        },
    );
    assert_eq!(state.selected, [ObjectId::new("o1")].into_iter().collect());
}

#[test]
pub(super) fn changing_space_clears_the_selection_and_the_bar() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('a')));
    apply_filter(&mut state, "name:road");
    state.focus = Pane::Spaces;
    update(&mut state, press(KeyCode::Char('j')));
    assert!(state.selected.is_empty());
    assert_eq!(state.filter_text, "");
}

#[test]
pub(super) fn j_in_the_preview_scrolls_it_and_keeps_the_selection() {
    let mut state = with_long_preview();
    state.focus = Pane::Preview;
    update(&mut state, press(KeyCode::Char('j')));
    update(&mut state, press(KeyCode::Down));
    assert_eq!(state.preview_scroll, 2);
    assert_eq!(state.selected_object, 0);
}

#[test]
pub(super) fn k_at_the_top_of_the_preview_stays_at_the_top() {
    let mut state = with_long_preview();
    state.focus = Pane::Preview;
    update(&mut state, press(KeyCode::Char('k')));
    assert_eq!(state.preview_scroll, 0);
}

#[test]
pub(super) fn page_keys_scroll_the_preview_only_when_it_has_focus() {
    let mut state = with_long_preview();
    state.focus = Pane::Objects;
    update(&mut state, press(KeyCode::PageDown));
    assert_eq!(state.preview_scroll, 0);
    let mut state = with_long_preview();
    update(&mut state, press(KeyCode::PageDown));
    assert_eq!(state.preview_scroll, 10);
    update(&mut state, press(KeyCode::PageUp));
    update(&mut state, press(KeyCode::PageUp));
    assert_eq!(state.preview_scroll, 0);
}

#[test]
pub(super) fn moving_to_another_object_puts_the_preview_back_at_the_top() {
    let mut state = with_long_preview();
    state.focus = Pane::Preview;
    update(&mut state, press(KeyCode::Char('j')));
    update(&mut state, press(KeyCode::Char('j')));
    assert_eq!(state.preview_scroll, 2);
    state.focus = Pane::Objects;
    update(&mut state, press(KeyCode::Char('j')));
    assert_eq!(state.selected_object, 1);
    assert_eq!(state.preview_scroll, 0);
}

/// Objects loaded, and the preview focused on a body long enough to scroll.
fn with_long_preview() -> AppState {
    let mut state = with_objects();
    state.focus = Pane::Preview;
    let body: String = (1..=40)
        .map(|n| {
            format!(
                "line {n:02}

"
            )
        })
        .collect();
    state.detail = crate::state::Load::Ready(crate::state::Detail {
        done: false,
        links: vec![],
        backlinks: vec![],
        description: None,
        body,
        ..Default::default()
    });
    state
}

#[test]
pub(super) fn holding_a_key_past_the_end_stops_at_the_last_row() {
    let mut state = with_long_preview();
    let limit = crate::render::preview_top_limit(&state);
    assert!(limit > 10, "the test body must be longer than the pane");
    for _ in 0..(limit + 50) {
        update(&mut state, press(KeyCode::Char('j')));
    }
    assert_eq!(state.preview_scroll, limit);
    update(&mut state, press(KeyCode::Char('k')));
    assert_eq!(
        state.preview_scroll,
        limit - 1,
        "the way back must not wait for the extra presses"
    );
}

/// Sixty objects in s1, with the Objects pane focused and the first one highlighted.
fn with_many_objects() -> AppState {
    let mut state = with_objects();
    let objects = (1..=60)
        .map(|n| object(&format!("o{n}"), "s1", &format!("Row {n:02}")))
        .collect();
    state.objects = crate::state::Load::Ready(objects);
    state
}

/// The object rows a real frame shows on the state's screen.
fn rows_drawn(state: &AppState) -> usize {
    let backend = ratatui::backend::TestBackend::new(state.screen.width, state.screen.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| crate::render::render(frame, state))
        .unwrap();
    let screen = terminal.backend().to_string();
    screen.matches("[ ] [T] Row").count()
}

#[test]
pub(super) fn page_keys_move_the_object_highlight_by_the_rows_on_screen() {
    for height in [24, 40] {
        let mut state = with_many_objects();
        state.screen.height = height;
        let page = rows_drawn(&state);
        assert!(page > 10 && page < 60, "{page} rows on screen");
        update(&mut state, press(KeyCode::PageDown));
        assert_eq!(state.selected_object, page);
        update(&mut state, press(KeyCode::PageUp));
        assert_eq!(state.selected_object, 0);
    }
}

#[test]
pub(super) fn page_keys_stop_at_the_first_and_last_object() {
    let mut state = with_many_objects();
    state.selected_object = 57;
    update(&mut state, press(KeyCode::PageDown));
    assert_eq!(state.selected_object, 59);
    assert!(update(&mut state, press(KeyCode::PageDown)).is_empty());
    assert_eq!(state.selected_object, 59);
    state.selected_object = 2;
    update(&mut state, press(KeyCode::PageUp));
    assert_eq!(state.selected_object, 0);
}

#[test]
pub(super) fn page_down_counts_only_the_objects_the_filter_shows() {
    let mut state = with_many_objects();
    apply_filter(&mut state, "name:\"Row 1\"");
    assert_eq!(state.visible_objects().len(), 10);
    update(&mut state, press(KeyCode::PageDown));
    assert_eq!(state.selected_object, 9);
}

#[test]
pub(super) fn page_down_moves_one_row_on_a_screen_too_small_for_the_list() {
    let mut state = with_many_objects();
    state.screen.height = 3;
    update(&mut state, press(KeyCode::PageDown));
    assert_eq!(state.selected_object, 1);
}

#[test]
pub(super) fn page_down_keeps_the_selection_and_the_preview_follows() {
    let mut state = with_many_objects();
    update(&mut state, press(KeyCode::Char(' ')));
    state.preview_scroll = 3;
    let request = state.detail_request;
    let cmds = update(&mut state, press(KeyCode::PageDown));
    assert_eq!(state.selected, [ObjectId::new("o1")].into_iter().collect());
    assert_eq!(state.preview_scroll, 0);
    assert_eq!(state.detail_request, request + 1);
    assert!(!cmds.is_empty(), "the new object's preview is asked for");
}

#[test]
pub(super) fn page_keys_do_nothing_in_the_spaces_and_types_panes() {
    for pane in [Pane::Spaces, Pane::Types] {
        let mut state = with_many_objects();
        state.focus = pane;
        let before = state.clone();
        assert!(update(&mut state, press(KeyCode::PageDown)).is_empty());
        assert_eq!(state, before);
    }
}
