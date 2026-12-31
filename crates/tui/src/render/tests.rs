use super::*;
use crate::review::Review;
use crate::schema_flow::{SchemaScreen, Stage};
use crate::state::{AppState, Load, Pane};
use anyherd_core::plan::Decision;
use anyherd_core::schema::SchemaStep;
use anyherd_core::ObjectId;
use anyherd_core::{ObjectSummary, ObjectType, Space, SpaceId};
use ratatui::{backend::TestBackend, Terminal};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier},
};

use crate::state::{Detail, Related};
mod copy_tests;
mod panes_tests;
mod snapshot_tests;
mod status_tests;

fn draw(state: &AppState) -> String {
    let mut terminal = Terminal::new(TestBackend::new(80, 14)).unwrap();
    terminal.draw(|frame| render(frame, state)).unwrap();
    terminal.backend().to_string()
}

fn related(id: &str, name: &str) -> Related {
    Related {
        id: ObjectId::new(id),
        name: name.into(),
    }
}

fn loaded() -> AppState {
    let space = Space {
        id: SpaceId::new("s1"),
        name: "Work".into(),
    };
    let mut state = AppState::new();
    state.spaces = Load::Ready(vec![
        space.clone(),
        Space {
            id: SpaceId::new("s2"),
            name: "Personal".into(),
        },
    ]);
    state.objects = Load::Ready(vec![
        ObjectSummary {
            id: ObjectId::new("o1"),
            space: space.id.clone(),
            name: "Write the spike".into(),
            type_key: "task".into(),
            template_for: None,
            template_default: false,
        },
        ObjectSummary {
            id: ObjectId::new("o2"),
            space: space.id.clone(),
            name: String::new(),
            type_key: "task".into(),
            template_for: None,
            template_default: false,
        },
    ]);
    state.detail = Load::Ready(Detail {
        done: false,
        type_id: Some("bafytype".into()),
        property_keys: vec!["done".into(), "linked_projects".into()],
        links: vec![related("o3", "Task two")],
        backlinks: vec![related("o4", "Project Alpha")],
        description: Some("Write the spike.".into()),
        body: "First **check** the *API*.\n\n- read `API-NOTES.md`\n- record results\n\n> Keep it short.\n"
            .to_string(),
    });
    state.types = Load::Ready(vec![
        ObjectType {
            key: "task".into(),
            name: "Task".into(),
        },
        ObjectType {
            key: "note".into(),
            name: "Note".into(),
        },
    ]);
    state.focus = Pane::Objects;
    state
}
