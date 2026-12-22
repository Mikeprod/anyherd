use super::*;

use anyherd_core::{ObjectId, Space, SpaceId};

use ratatui::{backend::TestBackend, Terminal};

#[test]
pub(super) fn snapshot_loaded_state() {
    insta::assert_snapshot!(draw(&loaded()));
}

#[test]
pub(super) fn snapshot_move_target_picker() {
    let mut state = loaded();
    state.move_target = Some(crate::move_flow::MoveTarget {
        roots: vec![ObjectId::new("o1")],
        spaces: vec![Space {
            id: SpaceId::new("s2"),
            name: "Personal".into(),
        }],
        cursor: 0,
    });
    insta::assert_snapshot!(draw(&state));
}

#[test]
pub(super) fn snapshot_review_list() {
    use anyherd_core::plan::{Graph, Node, Request};

    let node = |id: &str, space: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new(space),
        name: id.into(),
        type_key: "note".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("task-1", "src", &["note-1", "person-1"]));
    graph.insert(node("note-1", "src", &["note-2"]));
    graph.insert(node("note-2", "src", &[]));
    graph.insert(node("person-1", "other", &[]));
    let request = Request {
        roots: vec![ObjectId::new("task-1")],
        target: SpaceId::new("target"),
    };
    let review = Review::open(graph, request, Default::default()).expect("valid request");
    let mut state = loaded();
    state.review = Some(review);
    insta::assert_snapshot!(draw(&state));
}

#[test]
pub(super) fn snapshot_help_overlay() {
    // The overlay is centred on the screen, so it needs 22 rows to sit above the
    // two-row status bar. At 20 rows it would cover the status bar.
    let mut state = loaded();
    state.help_open = true;
    let mut terminal = Terminal::new(TestBackend::new(90, 22)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    insta::assert_snapshot!(terminal.backend().to_string());
}

#[test]
pub(super) fn snapshot_bulk_dry_run() {
    use crate::state::{BulkEdit, BulkStage};
    use anyherd_core::{PlanRow, PropertyValue, SetPlan};

    let mut state = loaded();
    state.bulk = Some(BulkEdit {
        targets: vec![ObjectId::new("o1"), ObjectId::new("o2")],
        stage: BulkStage::Preview {
            plan: SetPlan {
                key: "done".into(),
                value: PropertyValue::Checkbox(true),
                rows: vec![
                    PlanRow {
                        id: ObjectId::new("o1"),
                        from: Some(PropertyValue::Checkbox(false)),
                        changes: true,
                    },
                    PlanRow {
                        id: ObjectId::new("o2"),
                        from: Some(PropertyValue::Checkbox(true)),
                        changes: false,
                    },
                ],
            },
            typed: String::new(),
            error: None,
        },
    });
    insta::assert_snapshot!(draw(&state));
}

#[test]
pub(super) fn snapshot_bulk_picker() {
    use crate::state::{BulkEdit, BulkStage};
    use anyherd_core::Property;

    let property = |key: &str, name: &str, format: &str| Property {
        key: key.into(),
        name: name.into(),
        format: format.into(),
    };
    let mut state = loaded();
    state.bulk = Some(BulkEdit {
        targets: vec![ObjectId::new("o1")],
        stage: BulkStage::Choosing {
            on_type: vec![property("done", "Done", "checkbox")],
            everything: vec![
                property("description", "Description", "text"),
                property("done", "Done", "checkbox"),
                property("size_in_bytes", "Size", "number"),
            ],
            expanded: true,
            cursor: 0,
            message: None,
        },
    });
    insta::assert_snapshot!(draw(&state));
}

#[test]
pub(super) fn snapshot_spaces_failed() {
    let mut state = AppState::new();
    state.spaces = Load::Failed("unauthorized: check the API key".into());
    state.notice = Some("unauthorized: check the API key".into());
    insta::assert_snapshot!(draw(&state));
}

/// Draws `state` on a taller screen, for the log screen's list and records.
fn draw_tall(state: &AppState) -> String {
    let mut terminal = Terminal::new(TestBackend::new(90, 20)).unwrap();
    terminal.draw(|frame| render(frame, state)).unwrap();
    terminal.backend().to_string()
}

fn log_summary(
    started: u64,
    source: &str,
    target: &str,
    records: usize,
) -> crate::log_flow::LogSummary {
    crate::log_flow::LogSummary {
        started,
        source: source.into(),
        target: Some(target.into()),
        records,
    }
}

#[test]
pub(super) fn snapshot_move_log_list() {
    use crate::log_flow::{LogEntry, LogScreen};
    let mut state = loaded();
    state.log = Some(LogScreen {
        list: Load::Ready(vec![
            LogEntry {
                file: "1700000000-s1-to-s2.jsonl".into(),
                path: "/moves/1700000000-s1-to-s2.jsonl".into(),
                summary: Ok(log_summary(1_700_000_000, "s1", "s2", 7)),
            },
            LogEntry {
                file: "1600000000-s2-to-s1.jsonl".into(),
                path: "/moves/1600000000-s2-to-s1.jsonl".into(),
                summary: Err("move log line 2 is not a record".into()),
            },
        ]),
        cursor: 0,
        open: None,
    });
    insta::assert_snapshot!(draw_tall(&state));
}

#[test]
pub(super) fn snapshot_move_log_records() {
    use crate::log_flow::{LogScreen, OpenLog};
    use anyherd_move::log::Record;
    let mut state = loaded();
    state.log = Some(LogScreen {
        list: Load::Loading,
        cursor: 0,
        open: Some(OpenLog {
            file: "1700000000-s1-to-s2.jsonl".into(),
            path: "/moves/1700000000-s1-to-s2.jsonl".into(),
            records: Load::Ready(vec![
                Record::Plan {
                    started: 1_700_000_000,
                    source: "s1".into(),
                    target: "s2".into(),
                    roots: vec!["task-1".into()],
                    to_move: vec!["task-1".into(), "note-1".into()],
                },
                Record::CopyIntent {
                    old: "task-1".into(),
                    type_key: "task".into(),
                    at: 1_700_000_001,
                },
                Record::Copy {
                    old: "task-1".into(),
                    new: "task-2".into(),
                },
                Record::Verify {
                    passed: true,
                    detail: "2 copies".into(),
                },
            ]),
            scroll: 0,
        }),
    });
    insta::assert_snapshot!(draw_tall(&state));
}

#[test]
pub(super) fn snapshot_move_log_unreadable() {
    use crate::log_flow::{LogScreen, OpenLog};
    let mut state = loaded();
    state.log = Some(LogScreen {
        list: Load::Loading,
        cursor: 0,
        open: Some(OpenLog {
            file: "broken.jsonl".into(),
            path: "/moves/broken.jsonl".into(),
            records: Load::Failed("move log line 2 is not a record".into()),
            scroll: 0,
        }),
    });
    insta::assert_snapshot!(draw_tall(&state));
}

#[test]
pub(super) fn snapshot_schema_approval() {
    use crate::schema_flow::TypeSteps;
    let mut state = loaded();
    state.schema = Some(SchemaScreen {
        source: SpaceId::new("s2"),
        target: SpaceId::new("s1"),
        stage: Stage::Ready {
            types: vec![
                TypeSteps {
                    type_key: "task".into(),
                    result: Ok(vec![
                        SchemaStep::CreateProperty {
                            key: "due".into(),
                            format: "date".into(),
                        },
                        SchemaStep::CreateType {
                            key: "task".into(),
                            name: "Task".into(),
                            properties: vec![
                                anyherd_core::schema::PropertyDef::new("done", "checkbox"),
                                anyherd_core::schema::PropertyDef::new("due", "date"),
                            ],
                            plural_name: None,
                        },
                    ]),
                },
                TypeSteps {
                    type_key: "note".into(),
                    result: Ok(vec![]),
                },
            ],
            typed: String::new(),
            approved: 0,
            error: None,
        },
    });
    let mut terminal = Terminal::new(TestBackend::new(80, 22)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    insta::assert_snapshot!(terminal.backend().to_string());
}
