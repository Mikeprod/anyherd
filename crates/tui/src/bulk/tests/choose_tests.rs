use super::*;

use anyterm_core::SpaceId;

use crossterm::event::KeyCode;

use crate::state::BulkStage;

use crate::update::Cmd;

#[test]
pub(super) fn e_targets_only_the_highlighted_object() {
    let mut state = loaded();
    start(&mut state, Scope::Highlighted);
    assert_eq!(state.bulk.as_ref().unwrap().targets, vec![id("o1")]);
}

#[test]
pub(super) fn g_targets_the_selection_in_order() {
    let mut state = loaded();
    state.selected.insert(id("o3"));
    state.selected.insert(id("o2"));
    start(&mut state, Scope::Selection);
    assert_eq!(
        state.bulk.as_ref().unwrap().targets,
        vec![id("o2"), id("o3")]
    );
}

#[test]
pub(super) fn g_with_an_empty_selection_opens_nothing() {
    let mut state = loaded();
    start(&mut state, Scope::Selection);
    assert!(state.bulk.is_none());
    assert!(state.notice.is_some());
}

#[test]
pub(super) fn opening_asks_for_the_choices_of_the_targets_types() {
    let mut state = loaded();
    let cmds = start(&mut state, Scope::Highlighted);
    assert_eq!(
        cmds,
        vec![Cmd::LoadChoices {
            space: SpaceId::new("s1"),
            type_keys: vec!["task".into()],
        }]
    );
    assert_eq!(stage(&state), Some(&BulkStage::Loading));
}

#[test]
pub(super) fn the_list_shows_only_what_the_type_defines_and_a_collapsed_toggle() {
    let state = choosing();
    let rows = rows_now(&state);
    assert_eq!(
        keys_of(&rows),
        ["done"],
        "the task type defines only done as writable"
    );
    assert!(off_keys_of(&rows).is_empty());
    assert_eq!(rows.last(), Some(&Row::Toggle { expanded: false }));
}

#[test]
pub(super) fn the_toggle_shows_the_other_writable_properties_greyed_out() {
    let mut state = choosing();
    pick(&mut state, None);
    let rows = rows_now(&state);
    assert_eq!(keys_of(&rows), ["done"], "off-type rows cannot be picked");
    assert_eq!(off_keys_of(&rows), ["description", "size"]);
    assert_eq!(rows.last(), Some(&Row::Toggle { expanded: true }));
}

#[test]
pub(super) fn choosing_an_off_type_property_explains_why_and_stays_in_the_list() {
    let mut state = choosing();
    pick(&mut state, None);
    let rows = rows_now(&state);
    let off = rows
        .iter()
        .position(|row| matches!(row, Row::Off(property) if property.key == "description"))
        .unwrap();
    while cursor_now(&state) > off {
        on_key(&mut state, press(KeyCode::Char('k')));
    }
    on_key(&mut state, press(KeyCode::Enter));
    match stage(&state) {
        Some(BulkStage::Choosing { message, .. }) => {
            assert!(message
                .as_deref()
                .unwrap()
                .contains("not a property of this type"));
        }
        other => panic!("expected the list to stay open, got {other:?}"),
    }
}

#[test]
pub(super) fn a_type_that_defines_nothing_writable_explains_it_and_shows_the_space() {
    let mut state = loaded();
    start(&mut state, Scope::Highlighted);
    let lists = vec![vec!["status".into()]];
    on_choices_loaded(&mut state, SpaceId::new("s1"), Ok((definitions(), lists)));
    match stage(&state) {
        Some(BulkStage::Choosing {
            message, expanded, ..
        }) => {
            assert!(*expanded);
            assert!(message
                .as_deref()
                .unwrap()
                .contains("no property that can be set"));
        }
        other => panic!("expected the list, got {other:?}"),
    }
}

#[test]
pub(super) fn with_no_type_properties_the_space_is_listed_but_nothing_is_pickable() {
    let mut state = loaded();
    start(&mut state, Scope::Highlighted);
    on_choices_loaded(&mut state, SpaceId::new("s1"), Ok((definitions(), vec![])));
    assert!(keys_of(&rows_now(&state)).is_empty());
    assert_eq!(
        off_keys_of(&rows_now(&state)),
        ["description", "done", "size"]
    );
}

#[test]
pub(super) fn a_space_with_nothing_writable_closes_with_a_notice() {
    let mut state = loaded();
    start(&mut state, Scope::Highlighted);
    let props = vec![property("status", "Status", "select")];
    on_choices_loaded(&mut state, SpaceId::new("s1"), Ok((props, vec![])));
    assert!(state.bulk.is_none());
    assert!(state.notice.as_deref().unwrap().contains("no property"));
}
