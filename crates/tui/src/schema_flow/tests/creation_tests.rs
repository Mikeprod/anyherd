use super::*;

use anyherd_core::schema::SchemaStep;

use anyherd_core::SpaceId;

use crossterm::event::KeyCode;

use crate::update::Cmd;

#[test]
pub(super) fn a_typed_name_must_match_the_next_creation() {
    let mut state = ready(vec![plan_of("task", vec![create_type("task")])]);
    type_text(&mut state, "2");
    assert!(on_key(&mut state, press(KeyCode::Enter)).is_empty());
    if let Stage::Ready {
        error, approved, ..
    } = &state.schema.as_ref().unwrap().stage
    {
        assert!(error.as_deref().unwrap().contains("task"));
        assert_eq!(*approved, 0);
    } else {
        panic!("still ready");
    }
}

#[test]
pub(super) fn names_are_approved_one_by_one_and_the_last_starts_the_creations() {
    let prop = SchemaStep::CreateProperty {
        key: "due".into(),
        format: "date".into(),
    };
    let mut state = ready(vec![plan_of("task", vec![prop, create_type("task")])]);
    type_text(&mut state, "due");
    assert!(on_key(&mut state, press(KeyCode::Enter)).is_empty());
    assert!(matches!(
        &state.schema.as_ref().unwrap().stage,
        Stage::Ready { approved: 1, typed, .. } if typed.is_empty()
    ));
    type_text(&mut state, "task");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::ApplySchema { steps, .. } = &cmds[0] else {
        panic!("expected the apply");
    };
    assert_eq!(steps.len(), 2);
    assert_eq!(
        state.schema.as_ref().unwrap().stage,
        Stage::Applying {
            total: 2,
            held: vec![]
        }
    );
}

#[test]
pub(super) fn a_refused_type_is_held_out_and_the_rest_is_approved() {
    let mut state = ready(vec![
        plan_of("task", vec![create_type("task")]),
        TypeSteps {
            type_key: "note".into(),
            result: Err("property due is text in the target but date in the source".into()),
        },
    ]);
    type_text(&mut state, "task");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert_eq!(
        cmds,
        vec![Cmd::ApplySchema {
            target: SpaceId::new("dst"),
            steps: vec![create_type("task")],
        }]
    );
}

#[test]
pub(super) fn a_refused_type_holds_its_objects_out_and_the_move_stops_when_none_is_left() {
    let mut state = ready(vec![TypeSteps {
        type_key: "task".into(),
        result: Err("property due is text in the target but date in the source".into()),
    }]);
    assert!(on_key(&mut state, press(KeyCode::Enter)).is_empty());
    assert!(state.schema.is_none());
    assert!(state.copy.is_none());
    assert!(state.review.is_none());
    assert!(state.info.as_deref().unwrap().contains("nothing to copy"));
}

#[test]
pub(super) fn a_shared_property_is_listed_once() {
    let prop = SchemaStep::CreateProperty {
        key: "due".into(),
        format: "date".into(),
    };
    let mut state = ready(vec![
        plan_of("task", vec![prop.clone(), create_type("task")]),
        plan_of("note", vec![prop.clone(), create_type("note")]),
    ]);
    let mut cmds = Vec::new();
    for key in ["due", "task", "note"] {
        type_text(&mut state, key);
        cmds = on_key(&mut state, press(KeyCode::Enter));
    }
    let Cmd::ApplySchema { steps, .. } = &cmds[0] else {
        panic!("expected the apply");
    };
    assert_eq!(steps.len(), 3);
}
