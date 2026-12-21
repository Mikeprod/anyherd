use super::*;
use crate::review::Review;
use crate::schema_flow::{SchemaScreen, Stage};
use crate::state::{AppState, Load, Pane};
use anyterm_core::plan::Decision;
use anyterm_core::schema::SchemaStep;
use anyterm_core::ObjectId;
use anyterm_core::{ObjectSummary, ObjectType, Space, SpaceId};
use ratatui::{backend::TestBackend, Terminal};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier},
};

use crate::state::Detail;
mod copy_tests;
mod panes_tests;
mod snapshot_tests;
mod status_tests;

fn draw(state: &AppState) -> String {
    let mut terminal = Terminal::new(TestBackend::new(80, 14)).unwrap();
    terminal.draw(|frame| render(frame, state)).unwrap();
    terminal.backend().to_string()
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
        links: vec!["Task two".into()],
        backlinks: vec!["Project Alpha".into()],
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
