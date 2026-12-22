use super::*;

use anyherd_core::schema::SchemaStep;

use anyherd_core::{ObjectId, SpaceId};

use crossterm::event::{KeyCode, KeyEvent};

use crate::review::Review;

use crate::state::AppState;

use crossterm::event::KeyModifiers;

use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};
mod approval_tests;
mod creation_tests;

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn create_type(key: &str) -> SchemaStep {
    SchemaStep::CreateType {
        key: key.into(),
        name: key.into(),
        properties: vec![],
        plural_name: None,
    }
}

/// A review with one object `a` of type `task` in `src`, moving to `dst`.
fn review_of_a() -> Review {
    let mut graph = Graph::new();
    graph.insert(Node {
        id: ObjectId::new("a"),
        space: SpaceId::new("src"),
        name: "a".into(),
        type_key: "task".into(),
        refs: vec![],
    });
    let request = Request {
        roots: vec![ObjectId::new("a")],
        target: SpaceId::new("dst"),
    };
    Review::open(graph, request, MissingPolicy::Ask).unwrap()
}

fn state_with_review() -> AppState {
    let mut state = AppState::new();
    state.review = Some(review_of_a());
    state
}

/// A state with the approval ready, holding the given plans.
fn ready(types: Vec<TypeSteps>) -> AppState {
    let mut state = state_with_review();
    state.schema = Some(SchemaScreen {
        source: SpaceId::new("src"),
        target: SpaceId::new("dst"),
        stage: Stage::Ready {
            types,
            typed: String::new(),
            approved: 0,
            error: None,
        },
    });
    state
}

fn plan_of(type_key: &str, steps: Vec<SchemaStep>) -> TypeSteps {
    TypeSteps {
        type_key: type_key.into(),
        result: Ok(steps),
    }
}

fn type_text(state: &mut AppState, text: &str) {
    for ch in text.chars() {
        on_key(state, press(KeyCode::Char(ch)));
    }
}
