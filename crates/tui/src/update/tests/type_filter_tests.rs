use super::*;

use anyterm_core::{ObjectType, SpaceId};

use crossterm::event::KeyCode;

use crate::state::{Load, Pane};

#[test]
pub(super) fn a_type_term_reloads_the_objects_of_that_type() {
    let mut state = with_types();
    let cmds = apply_filter(&mut state, "type:note");
    assert_eq!(
        cmds,
        vec![objects_of("s1", Some("note"), state.objects_generation)]
    );
    assert_eq!(state.type_filter, Some(object_type("note")));
}

#[test]
pub(super) fn a_type_term_waits_until_types_are_loaded() {
    let mut state = with_objects();
    apply_filter(&mut state, "type:task");
    assert!(state
        .filter_error
        .as_deref()
        .unwrap()
        .contains("not loaded"));
    assert_eq!(state.filter_draft.as_deref(), Some("type:task"));
}

#[test]
pub(super) fn a_key_resolves_when_another_type_shares_its_name() {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::TypesLoaded {
            space: SpaceId::new("s1"),
            result: Ok(vec![
                ObjectType {
                    key: "article".into(),
                    name: "Article".into(),
                },
                ObjectType {
                    key: "article_2".into(),
                    name: "Article".into(),
                },
            ]),
        },
    );
    state.focus = Pane::Objects;
    let cmds = apply_filter(&mut state, "type:article");
    assert_eq!(
        cmds,
        vec![objects_of("s1", Some("article"), state.objects_generation)]
    );
    assert_eq!(state.filter_error, None);
}

#[test]
pub(super) fn a_type_term_matching_no_type_is_rejected() {
    let mut state = with_types();
    apply_filter(&mut state, "type:zzz");
    assert!(state
        .filter_error
        .as_deref()
        .unwrap()
        .contains("no type matches"));
    assert_eq!(state.type_filter, None);
}

#[test]
pub(super) fn space_writes_the_type_term_into_the_bar() {
    let mut state = with_types();
    update(&mut state, press(KeyCode::Char(' ')));
    assert_eq!(state.filter_text, "type=task");
}

#[test]
pub(super) fn capital_f_clears_the_whole_bar() {
    let mut state = with_types();
    update(&mut state, press(KeyCode::Char(' ')));
    update(&mut state, press(KeyCode::Char('/')));
    update(&mut state, press(KeyCode::Esc));
    state.focus = Pane::Preview;
    update(&mut state, press(KeyCode::Char('F')));
    assert_eq!(state.filter_text, "");
    assert_eq!(state.type_filter, None);
}

#[test]
pub(super) fn space_in_types_filters_objects_by_the_highlighted_type() {
    let mut state = with_types();
    let cmds = update(&mut state, press(KeyCode::Char(' ')));
    assert_eq!(
        cmds,
        vec![objects_of("s1", Some("task"), state.objects_generation)]
    );
    assert_eq!(state.type_filter, Some(object_type("task")));
    assert_eq!(state.objects, Load::Loading);
}

#[test]
pub(super) fn space_on_the_active_filter_clears_it() {
    let mut state = with_types();
    update(&mut state, press(KeyCode::Char(' ')));
    let cmds = update(&mut state, press(KeyCode::Char(' ')));
    assert_eq!(cmds, vec![objects_of("s1", None, state.objects_generation)]);
    assert_eq!(state.type_filter, None);
}

#[test]
pub(super) fn f_no_longer_filters_by_type() {
    let mut state = with_types();
    let cmds = update(&mut state, press(KeyCode::Char('f')));
    assert!(cmds.is_empty());
    assert_eq!(state.type_filter, None);
}

#[test]
pub(super) fn capital_f_clears_the_filter_from_any_pane() {
    let mut state = with_types();
    update(&mut state, press(KeyCode::Char(' ')));
    state.focus = Pane::Preview;
    let cmds = update(&mut state, press(KeyCode::Char('F')));
    assert_eq!(cmds, vec![objects_of("s1", None, state.objects_generation)]);
    assert_eq!(state.type_filter, None);
}

#[test]
pub(super) fn capital_f_without_a_filter_does_nothing() {
    let mut state = with_types();
    let cmds = update(&mut state, press(KeyCode::Char('F')));
    assert!(cmds.is_empty());
}

#[test]
pub(super) fn stale_filtered_reply_is_ignored_after_the_filter_changes() {
    let mut state = with_types();
    update(&mut state, press(KeyCode::Char(' '))); // filter: task
    update(&mut state, press(KeyCode::Char('F'))); // back to all
    let cmds = update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: Some("task".into()),
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![object("o1", "s1", "Task")])),
        },
    );
    assert!(cmds.is_empty());
    assert_eq!(state.objects, Load::Loading);
}

#[test]
pub(super) fn changing_space_clears_the_type_filter() {
    let mut state = with_types();
    update(&mut state, press(KeyCode::Char(' ')));
    state.focus = Pane::Spaces;
    let cmds = update(&mut state, press(KeyCode::Char('j')));
    assert_eq!(state.type_filter, None);
    assert!(cmds.contains(&objects_of("s2", None, state.objects_generation)));
}
