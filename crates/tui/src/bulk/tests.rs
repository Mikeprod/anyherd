use super::*;

use anyterm_core::{ObjectId, Property, PropertyValue, SpaceId};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::state::{AppState, BulkStage};

use crate::update::Cmd;

use crate::state::Load;
use anyterm_core::{ObjectSummary, SetPlan, Space};
mod choose_tests;
mod confirm_tests;
mod value_tests;

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn type_text(state: &mut AppState, text: &str) {
    for ch in text.chars() {
        on_key(state, press(KeyCode::Char(ch)));
    }
}

fn property(key: &str, name: &str, format: &str) -> Property {
    Property {
        key: key.into(),
        name: name.into(),
        format: format.into(),
    }
}

fn id(value: &str) -> ObjectId {
    ObjectId::new(value)
}

/// Space s1 with objects o1, o2 and o3 of type `task`, o1 highlighted.
fn loaded() -> AppState {
    let mut state = AppState::new();
    state.spaces = Load::Ready(vec![Space {
        id: SpaceId::new("s1"),
        name: "Work".into(),
    }]);
    state.objects = Load::Ready(
        ["o1", "o2", "o3"]
            .iter()
            .map(|value| ObjectSummary {
                id: id(value),
                space: SpaceId::new("s1"),
                name: format!("Task {value}"),
                type_key: "task".into(),
                template_for: None,
                template_default: false,
            })
            .collect(),
    );
    state
}

fn definitions() -> Vec<Property> {
    vec![
        property("description", "Description", "text"),
        property("done", "Done", "checkbox"),
        property("status", "Status", "select"),
        property("size", "Size", "number"),
        property("due_date", "Due", "date"),
    ]
}

/// Defined keys of a task type in a test: done, status and due_date.
fn task_lists() -> Vec<Vec<String>> {
    vec![vec!["done".into(), "status".into(), "due_date".into()]]
}

/// Opens `e` on o1 and delivers the choices.
fn choosing() -> AppState {
    let mut state = loaded();
    start(&mut state, Scope::Highlighted);
    on_choices_loaded(
        &mut state,
        SpaceId::new("s1"),
        Ok((definitions(), task_lists())),
    );
    state
}

/// Moves the cursor down to `key` (or the toggle when `None`) and presses Enter.
fn pick(state: &mut AppState, key: Option<&str>) -> Vec<Cmd> {
    for _ in 0..20 {
        if highlighted_key(state).as_deref() == key {
            break;
        }
        on_key(state, press(KeyCode::Char('j')));
    }
    on_key(state, press(KeyCode::Enter))
}

/// Keys of the pickable rows.
fn keys_of(rows: &[Row]) -> Vec<&str> {
    rows.iter()
        .filter_map(|row| match row {
            Row::Pick(property) => Some(property.key.as_str()),
            Row::Off(_) | Row::Toggle { .. } => None,
        })
        .collect()
}

/// Keys of the rows shown greyed out.
fn off_keys_of(rows: &[Row]) -> Vec<&str> {
    rows.iter()
        .filter_map(|row| match row {
            Row::Off(property) => Some(property.key.as_str()),
            Row::Pick(_) | Row::Toggle { .. } => None,
        })
        .collect()
}

fn preview(state: &AppState) -> &SetPlan {
    match stage(state) {
        Some(BulkStage::Preview { plan, .. }) => plan,
        other => panic!("expected a preview, got {other:?}"),
    }
}

fn to_preview(current: Vec<(ObjectId, Option<PropertyValue>)>) -> AppState {
    let mut state = choosing();
    pick(&mut state, Some("done"));
    type_text(&mut state, "true");
    on_key(&mut state, press(KeyCode::Enter));
    on_current_values_loaded(&mut state, SpaceId::new("s1"), "done".into(), Ok(current));
    state
}
