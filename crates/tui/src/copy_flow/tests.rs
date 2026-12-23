use super::*;

use anyherd_core::{ObjectId, SpaceId};

use anyherd_move::Duplicate;

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::AppState;

use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};
use anyherd_move::Candidate;
use anyherd_move::TemplateConflict;
use crossterm::event::KeyModifiers;

use crate::review::Review;
mod default_tests;
mod flow_tests;
mod progress_tests;
mod template_tests;

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn duplicate_of(id: &str, name: &str) -> Duplicate {
    Duplicate {
        source: ObjectId::new(id),
        name: name.into(),
        type_key: "task".into(),
        body: "moved body".into(),
        values: Default::default(),
        existing: vec![Candidate {
            id: ObjectId::new("old"),
            body: "existing body".into(),
            values: Default::default(),
        }],
    }
}

/// A review with one object `a` of type `task` in `src`, moving to `dst`. The
/// duplicate check has been answered with `duplicates`.
fn state_checked(duplicates: Vec<Duplicate>) -> AppState {
    state_checked_with(TargetChecks {
        duplicates,
        reused_files: vec![],
        templates: vec![],
        defaults: vec![],
    })
}

/// A moved default template `id` that would replace the target's default "Old".
fn default_conflict(id: &str, name: &str) -> anyherd_move::DefaultConflict {
    anyherd_move::DefaultConflict {
        source: ObjectId::new(id),
        name: name.into(),
        type_key: "task".into(),
        current: ObjectId::new("d-old"),
        current_name: "Old".into(),
    }
}

/// A conflict between the moved template `id` and a target template of its name.
fn template_conflict(id: &str, name: &str) -> TemplateConflict {
    TemplateConflict {
        source: ObjectId::new(id),
        name: name.into(),
        type_key: "task".into(),
        moved: "Agenda".into(),
        there: "Other".into(),
        values: vec![],
    }
}

/// `state_checked`, with the target checks given as they are.
fn state_checked_with(checks: TargetChecks) -> AppState {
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
    let mut state = AppState::new();
    state.review = Some(Review::open(graph, request, MissingPolicy::Ask).unwrap());
    open(&mut state, &[]);
    on_duplicates(&mut state, SpaceId::new("dst"), Ok(checks));
    state
}

fn state_with_review() -> AppState {
    state_checked(vec![])
}

fn type_text(state: &mut AppState, text: &str) {
    for ch in text.chars() {
        on_key(state, press(KeyCode::Char(ch)));
    }
}
