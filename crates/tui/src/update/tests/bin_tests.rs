use super::*;

use anyterm_core::SpaceId;

use crossterm::event::KeyCode;

use crate::state::{Load, Pane};

#[test]
pub(super) fn the_bin_row_is_the_first_row_of_types_and_is_highlighted_at_start() {
    let mut state = with_spaces();
    state.focus = Pane::Types;
    assert_eq!(state.selected_type, 0);
    assert_eq!(state.selected_type(), None, "the Bin is not a type");
}

#[test]
pub(super) fn space_on_the_bin_row_lists_the_bin() {
    let mut state = with_types();
    state.selected_type = 0;
    let cmds = update(&mut state, press(KeyCode::Char(' ')));
    assert_eq!(
        cmds,
        vec![Cmd::LoadBin {
            space: SpaceId::new("s1")
        }]
    );
    assert_eq!(state.filter_text, "archived");
    assert!(state.filter.shows_bin());
    assert_eq!(state.type_filter, None);
    assert_eq!(state.objects, Load::Loading);
}

#[test]
pub(super) fn space_on_the_bin_row_again_leaves_the_bin() {
    let mut state = with_types();
    state.selected_type = 0;
    update(&mut state, press(KeyCode::Char(' ')));
    let cmds = update(&mut state, press(KeyCode::Char(' ')));
    assert_eq!(cmds, vec![objects_of("s1", None, state.objects_generation)]);
    assert!(!state.filter.shows_bin());
    assert_eq!(state.filter_text, "");
}

#[test]
pub(super) fn the_bin_loads_without_waiting_for_the_types() {
    let mut state = with_spaces();
    state.focus = Pane::Types;
    assert_eq!(state.types, Load::Loading);
    let cmds = update(&mut state, press(KeyCode::Char(' ')));
    assert_eq!(
        cmds,
        vec![Cmd::LoadBin {
            space: SpaceId::new("s1")
        }]
    );
}

#[test]
pub(super) fn the_bin_reply_fills_the_list() {
    let mut state = with_types();
    state.selected_type = 0;
    update(&mut state, press(KeyCode::Char(' ')));
    update(
        &mut state,
        bin_loaded("s1", vec![object("b1", "s1", "Old note")]),
    );
    assert_eq!(
        state
            .visible_objects()
            .iter()
            .map(|o| o.id.as_str())
            .collect::<Vec<_>>(),
        vec!["b1"]
    );
}

#[test]
pub(super) fn a_bin_reply_after_leaving_the_bin_is_ignored() {
    let mut state = with_types();
    state.selected_type = 0;
    update(&mut state, press(KeyCode::Char(' ')));
    update(&mut state, press(KeyCode::Char(' ')));
    update(
        &mut state,
        bin_loaded("s1", vec![object("b1", "s1", "Old note")]),
    );
    assert_eq!(
        state.objects,
        Load::Loading,
        "the list still waits for the normal load"
    );
}

#[test]
pub(super) fn the_bin_cannot_be_combined_with_a_type_in_the_bar() {
    let mut state = with_types();
    state.filter_draft = Some("archived type:task".to_owned());
    let cmds = update(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty());
    assert!(state.filter_error.is_some(), "the bar keeps the error");
    assert!(!state.filter.shows_bin());
}

#[test]
pub(super) fn move_edit_and_bulk_actions_are_refused_in_the_bin() {
    let mut state = with_types();
    state.selected_type = 0;
    update(&mut state, press(KeyCode::Char(' ')));
    update(
        &mut state,
        bin_loaded("s1", vec![object("b1", "s1", "Old note")]),
    );
    state.focus = Pane::Objects;
    update(&mut state, press(KeyCode::Char('m')));
    assert!(state.move_target.is_none() && state.move_load.is_none());
    update(&mut state, press(KeyCode::Char('e')));
    assert!(state.bulk.is_none());
    update(&mut state, press(KeyCode::Char('g')));
    assert!(state.bulk.is_none());
    assert!(
        state
            .notice
            .as_deref()
            .is_some_and(|n| n.contains("allows only [R] restore")),
        "{:?}",
        state.notice
    );
}
