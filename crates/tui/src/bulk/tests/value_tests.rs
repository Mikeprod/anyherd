use super::*;

use anyterm_core::{PropertyValue, SpaceId};

use crossterm::event::KeyCode;

use crate::state::BulkStage;

use crate::update::Cmd;

#[test]
pub(super) fn choosing_a_property_asks_for_its_value() {
    let mut state = choosing();
    pick(&mut state, Some("done"));
    match stage(&state) {
        Some(BulkStage::Value { property, .. }) => assert_eq!(property.key, "done"),
        other => panic!("expected the value prompt, got {other:?}"),
    }
}

#[test]
pub(super) fn a_value_the_format_refuses_stays_in_the_prompt() {
    let mut state = choosing();
    pick(&mut state, Some("done"));
    type_text(&mut state, "yes");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty());
    match stage(&state) {
        Some(BulkStage::Value { error, .. }) => assert!(error.is_some()),
        other => panic!("expected the prompt with an error, got {other:?}"),
    }
}

#[test]
pub(super) fn a_valid_value_reads_the_current_values_of_the_targets() {
    let mut state = choosing();
    pick(&mut state, Some("done"));
    type_text(&mut state, "true");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert_eq!(
        cmds,
        vec![Cmd::ReadCurrentValues {
            space: SpaceId::new("s1"),
            key: "done".into(),
            targets: vec![id("o1")],
        }]
    );
}

#[test]
pub(super) fn the_preview_lists_writes_and_writes_nothing_yet() {
    let state = to_preview(vec![
        (id("o1"), Some(PropertyValue::Checkbox(false))),
        (id("o2"), Some(PropertyValue::Checkbox(true))),
    ]);
    let plan = preview(&state);
    assert_eq!(plan.writes(), vec![id("o1")]);
    assert_eq!(plan.rows.len(), 2);
}

#[test]
pub(super) fn an_edit_that_changes_nothing_closes_with_a_message() {
    let state = to_preview(vec![(id("o1"), Some(PropertyValue::Checkbox(true)))]);
    assert!(state.bulk.is_none());
    assert!(state.info.as_deref().unwrap().contains("nothing to write"));
}

#[test]
pub(super) fn a_failed_read_closes_the_edit_with_the_error() {
    let mut state = choosing();
    pick(&mut state, Some("done"));
    type_text(&mut state, "true");
    on_key(&mut state, press(KeyCode::Enter));
    on_current_values_loaded(
        &mut state,
        SpaceId::new("s1"),
        "done".into(),
        Err(crate::update::ObjectFailure {
            object: Some(ObjectId::new("o1")),
            text: "unauthorized".into(),
        }),
    );
    assert!(state.bulk.is_none());
    assert_eq!(
        state.notice.as_deref(),
        Some("could not read done on Task o1: unauthorized")
    );
}

#[test]
pub(super) fn escape_in_the_picker_cancels_and_late_choices_are_ignored() {
    let mut state = loaded();
    start(&mut state, Scope::Highlighted);
    on_key(&mut state, press(KeyCode::Esc));
    let cmds = on_choices_loaded(
        &mut state,
        SpaceId::new("s1"),
        Ok((definitions(), task_lists())),
    );
    assert!(cmds.is_empty());
    assert!(state.bulk.is_none());
}
