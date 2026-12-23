use super::*;

use anyherd_core::{PropertyValue, SpaceId};

use crossterm::event::KeyCode;

use crate::state::BulkStage;

use crate::update::Cmd;

#[test]
pub(super) fn enter_without_the_typed_count_does_not_write() {
    let mut state = to_preview(vec![
        (id("o1"), Some(PropertyValue::Checkbox(false))),
        (id("o2"), Some(PropertyValue::Checkbox(false))),
    ]);
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty(), "two writes need the count 2");
    assert!(matches!(stage(&state), Some(BulkStage::Preview { .. })));
}

#[test]
pub(super) fn the_typed_count_starts_the_write_of_the_changed_objects_only() {
    let mut state = to_preview(vec![
        (id("o1"), Some(PropertyValue::Checkbox(false))),
        (id("o2"), Some(PropertyValue::Checkbox(true))),
        (id("o3"), None),
    ]);
    type_text(&mut state, "2");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert_eq!(
        cmds,
        vec![Cmd::WriteProperty {
            space: SpaceId::new("s1"),
            key: "done".into(),
            value: PropertyValue::Checkbox(true),
            ids: vec![id("o1"), id("o3")],
        }]
    );
    assert!(matches!(
        stage(&state),
        Some(BulkStage::Writing { total: 2, .. })
    ));
}

#[test]
pub(super) fn escape_cancels_the_preview_without_writing() {
    let mut state = to_preview(vec![(id("o1"), Some(PropertyValue::Checkbox(false)))]);
    let cmds = on_key(&mut state, press(KeyCode::Esc));
    assert!(cmds.is_empty());
    assert!(state.bulk.is_none());
}

#[test]
pub(super) fn space_does_not_select_objects_while_an_edit_is_open() {
    let mut state = loaded();
    start(&mut state, Scope::Highlighted);
    on_key(&mut state, press(KeyCode::Char(' ')));
    assert!(state.selected.is_empty(), "space is not an edit key here");
}

#[test]
pub(super) fn a_partial_write_failure_reports_how_far_it_got() {
    let mut state = to_preview(vec![
        (id("o1"), Some(PropertyValue::Checkbox(false))),
        (id("o2"), Some(PropertyValue::Checkbox(false))),
    ]);
    type_text(&mut state, "2");
    on_key(&mut state, press(KeyCode::Enter));
    on_written(
        &mut state,
        "done".into(),
        2,
        1,
        Some("API returned 500".into()),
        None,
        vec![],
    );
    assert!(state.bulk.is_none());
    let notice = state.notice.unwrap();
    assert!(notice.contains("after 1 of 2"), "{notice}");
}

#[test]
pub(super) fn a_failed_write_names_the_object_it_failed_on() {
    let mut state = to_preview(vec![
        (id("o1"), Some(PropertyValue::Checkbox(false))),
        (id("o2"), Some(PropertyValue::Checkbox(false))),
    ]);
    state.objects = crate::state::Load::Ready(vec![anyherd_core::ObjectSummary {
        id: id("o2"),
        space: anyherd_core::SpaceId::new("s1"),
        name: "Beta".into(),
        type_key: "task".into(),
        template_for: None,
        template_default: false,
    }]);
    type_text(&mut state, "2");
    on_key(&mut state, press(KeyCode::Enter));
    on_written(
        &mut state,
        "done".into(),
        2,
        1,
        Some("API returned 500".into()),
        Some(id("o2")),
        vec![],
    );
    let notice = state.notice.unwrap();
    assert!(notice.contains(", at Beta: API returned 500"), "{notice}");
    assert!(!notice.contains("o2"), "the id is not shown: {notice}");
}

#[test]
pub(super) fn a_failed_write_on_an_object_not_in_the_list_says_so_in_words() {
    let mut state = to_preview(vec![(id("o1"), Some(PropertyValue::Checkbox(false)))]);
    state.objects = crate::state::Load::Ready(vec![]);
    type_text(&mut state, "1");
    on_key(&mut state, press(KeyCode::Enter));
    on_written(
        &mut state,
        "done".into(),
        1,
        0,
        Some("API returned 500".into()),
        Some(id("o1")),
        vec![],
    );
    let notice = state.notice.unwrap();
    assert!(notice.contains("at an object without a name"), "{notice}");
    assert!(!notice.contains("o1"), "the id is not shown: {notice}");
}

#[test]
pub(super) fn a_finished_write_reports_the_count_and_the_first_warning() {
    let mut state = to_preview(vec![(id("o1"), Some(PropertyValue::Checkbox(false)))]);
    type_text(&mut state, "1");
    on_key(&mut state, press(KeyCode::Enter));
    on_written(
        &mut state,
        "done".into(),
        1,
        1,
        None,
        None,
        vec!["not on type".into()],
    );
    let info = state.info.unwrap();
    assert!(info.contains("set done on 1 object"));
    assert!(info.contains("not on type"));
}
