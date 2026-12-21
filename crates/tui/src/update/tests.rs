use super::*;

use anyterm_backend::ObjectPage;
use anyterm_core::{ObjectId, ObjectSummary, ObjectType, Space, SpaceId};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::state::{AppState, Pane};

mod bin_tests;
mod filter_bar_tests;
mod keys_tests;
mod labels_tests;
mod load_tests;
mod paging_tests;
mod selection_tests;
mod type_filter_tests;

fn press(code: KeyCode) -> Msg {
    Msg::Key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn space(id: &str, name: &str) -> Space {
    Space {
        id: SpaceId::new(id),
        name: name.into(),
    }
}

fn object(id: &str, space: &str, name: &str) -> ObjectSummary {
    ObjectSummary {
        id: ObjectId::new(id),
        space: SpaceId::new(space),
        name: name.into(),
        type_key: "task".into(),
        template_for: None,
        template_default: false,
    }
}

fn object_type(key: &str) -> ObjectType {
    ObjectType {
        key: key.into(),
        name: key.into(),
    }
}

/// Init, then spaces s1 ("Work") and s2 ("Personal") arrive.
fn with_spaces() -> AppState {
    let mut state = AppState::new();
    update(&mut state, Msg::Init);
    update(
        &mut state,
        Msg::SpacesLoaded(Ok(vec![space("s1", "Work"), space("s2", "Personal")])),
    );
    state
}

/// `with_spaces`, then the types of s1 ("task", "note") arrive.
fn with_types() -> AppState {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::TypesLoaded {
            space: SpaceId::new("s1"),
            result: Ok(vec![object_type("task"), object_type("note")]),
        },
    );
    state.focus = Pane::Types;
    // Row 0 is the Bin, so the first type is row 1, as these tests expect.
    state.selected_type = 1;
    state
}

fn objects_of(space: &str, type_key: Option<&str>, generation: u64) -> Cmd {
    Cmd::LoadObjects {
        space: SpaceId::new(space),
        type_key: type_key.map(str::to_owned),
        generation,
        offset: 0,
    }
}

fn bin_loaded(space: &str, objects: Vec<ObjectSummary>) -> Msg {
    Msg::BinLoaded {
        space: SpaceId::new(space),
        result: Ok(objects),
    }
}

/// `with_spaces`, then the objects of s1 arrive: "Roadmap" and "Groceries".
fn with_objects() -> AppState {
    let mut state = with_spaces();
    update(
        &mut state,
        Msg::ObjectsLoaded {
            space: SpaceId::new("s1"),
            type_key: None,
            generation: 1,
            offset: 0,
            result: Ok(ObjectPage::whole(vec![
                object("o1", "s1", "Roadmap"),
                object("o2", "s1", "Groceries"),
            ])),
        },
    );
    state.focus = Pane::Objects;
    state
}

/// Types each character into the open filter bar.
fn type_text(state: &mut AppState, text: &str) {
    for ch in text.chars() {
        update(state, press(KeyCode::Char(ch)));
    }
}

/// Opens the bar, types `text` and presses enter. Use on a state whose bar is closed.
fn apply_filter(state: &mut AppState, text: &str) -> Vec<Cmd> {
    update(state, press(KeyCode::Char('/')));
    type_text(state, text);
    update(state, press(KeyCode::Enter))
}

fn visible_names(state: &AppState) -> Vec<String> {
    state
        .visible_objects()
        .iter()
        .map(|object| object.name.clone())
        .collect()
}
