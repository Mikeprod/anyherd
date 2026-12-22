use super::*;

use anyherd_core::{ObjectId, SpaceId};

use ratatui::{backend::TestBackend, Terminal};

#[test]
pub(super) fn the_copy_screen_says_what_it_copies_and_asks_for_the_count() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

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
    state.review = Some(crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap());
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        anyherd_core::SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    state.copy.as_mut().unwrap().action = Some(crate::copy_flow::CopyAction::Copy);
    let mut terminal = Terminal::new(TestBackend::new(90, 12)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(
        screen.contains("Copy 1 objects from src to dst."),
        "{screen}"
    );
    assert!(
        screen.contains("Type 1 to copy and press enter."),
        "{screen}"
    );
}

/// The confirm prompt names the chosen action, so `P` never reads as a copy.
#[test]
pub(super) fn the_confirm_prompt_names_the_chosen_action() {
    use crate::copy_flow::CopyAction;
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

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
    state.review = Some(crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap());
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    let cases = [
        (CopyAction::Move, "Type 1 to move and press enter."),
        (
            CopyAction::MoveForGood,
            "Type 1 to move for good and press enter.",
        ),
        (CopyAction::Copy, "Type 1 to copy and press enter."),
    ];
    for (action, expected) in cases {
        state.copy.as_mut().unwrap().action = Some(action);
        let mut terminal = Terminal::new(TestBackend::new(90, 12)).unwrap();
        terminal.draw(|frame| render(frame, &state)).unwrap();
        let screen = terminal.backend().to_string();
        assert!(screen.contains(expected), "{action:?}: {screen}");
    }
}

#[test]
pub(super) fn the_count_is_asked_for_only_after_an_action_is_chosen() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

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
    state.review = Some(crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap());
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        anyherd_core::SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    let mut terminal = Terminal::new(TestBackend::new(100, 16)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(screen.contains("Choose m, k or P first."), "{screen}");
    assert!(!screen.contains("Type 1 and press enter"), "{screen}");
}

#[test]
pub(super) fn the_copy_screen_counts_bin_links_apart_from_the_dropped_links() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("a", &["b", "c"]));
    graph.insert(node("b", &[]));
    graph.insert(node("c", &[]));
    graph.mark_archived(ObjectId::new("b"));
    let request = Request {
        roots: vec![ObjectId::new("a")],
        target: SpaceId::new("dst"),
    };
    let mut review = crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap();
    review
        .decide(ObjectId::new("c"), Decision::Drop)
        .expect("a drop is always allowed");
    let mut state = AppState::new();
    state.review = Some(review);
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    let mut terminal = Terminal::new(TestBackend::new(90, 20)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(
        screen.contains("Links dropped: 1. Dependencies kept in the source: 0."),
        "the Bin link is not counted as dropped: {screen}"
    );
    assert!(screen.contains("In the Bin, not copied:"), "{screen}");
    assert!(screen.contains("  b"), "{screen}");
}

#[test]
pub(super) fn the_copy_screen_names_each_mention_of_a_bin_object() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request, Via};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("a", &["b"]));
    graph.insert(node("b", &[]));
    graph.set_links(ObjectId::new("a"), [(ObjectId::new("b"), Via::Mention)]);
    graph.mark_archived(ObjectId::new("b"));
    let request = Request {
        roots: vec![ObjectId::new("a")],
        target: SpaceId::new("dst"),
    };
    let review = crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap();
    let mut state = AppState::new();
    state.review = Some(review);
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    let mut terminal = Terminal::new(TestBackend::new(90, 20)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(
        screen.contains("a mentions b"),
        "the mention is named before the run: {screen}"
    );
}

#[test]
pub(super) fn the_copy_screen_names_each_link_to_a_bin_object() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request, Via};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("a", &["b"]));
    graph.insert(node("b", &[]));
    graph.set_links(ObjectId::new("a"), [(ObjectId::new("b"), Via::BodyLink)]);
    graph.mark_archived(ObjectId::new("b"));
    let request = Request {
        roots: vec![ObjectId::new("a")],
        target: SpaceId::new("dst"),
    };
    let review = crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap();
    let mut state = AppState::new();
    state.review = Some(review);
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    let mut terminal = Terminal::new(TestBackend::new(90, 20)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(
        screen.contains("a links to b (body link)"),
        "the link is named before the run: {screen}"
    );
}

#[test]
pub(super) fn the_copy_screen_shows_the_count_while_it_runs() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

    let mut graph = Graph::new();
    for name in ["a", "b"] {
        graph.insert(Node {
            id: ObjectId::new(name),
            space: SpaceId::new("src"),
            name: name.into(),
            type_key: "task".into(),
            refs: vec![],
        });
    }
    let request = Request {
        roots: vec![ObjectId::new("a"), ObjectId::new("b")],
        target: SpaceId::new("dst"),
    };
    let mut state = AppState::new();
    state.review = Some(crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap());
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    crate::update::update(
        &mut state,
        crate::update::Msg::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char('k'),
            crossterm::event::KeyModifiers::NONE,
        )),
    );
    crate::update::update(
        &mut state,
        crate::update::Msg::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char('2'),
            crossterm::event::KeyModifiers::NONE,
        )),
    );
    crate::update::update(
        &mut state,
        crate::update::Msg::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Enter,
            crossterm::event::KeyModifiers::NONE,
        )),
    );
    crate::update::update(
        &mut state,
        crate::update::Msg::CopyProgress {
            target: SpaceId::new("dst"),
            done: 1,
            total: 2,
        },
    );
    let mut terminal = Terminal::new(TestBackend::new(90, 16)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(screen.contains("Copied 1 of 2 objects"), "{screen}");
    assert!(screen.contains("Copying, please wait."), "{screen}");
}

#[test]
pub(super) fn the_bin_list_names_every_object_one_to_a_line() {
    let names: Vec<String> = ["a", "b", "c", "d", "e"]
        .iter()
        .map(|name| name.to_string())
        .collect();
    let lines: Vec<String> = bin_name_lines(&names, Style::new())
        .iter()
        .map(|line| line.to_string())
        .collect();
    assert_eq!(lines[0], "In the Bin, not copied:");
    assert_eq!(&lines[1..], &["  a", "  b", "  c", "  d", "  e"]);
}

#[test]
pub(super) fn the_count_prompt_stays_visible_when_there_are_duplicates() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};
    use anyherd_move::Duplicate;

    let mut graph = Graph::new();
    graph.insert(Node {
        id: ObjectId::new("a"),
        space: SpaceId::new("src"),
        name: "Manual move - Project Alpha".into(),
        type_key: "task".into(),
        refs: vec![],
    });
    let mut state = AppState::new();
    state.review = Some(
        crate::review::Review::open(
            graph,
            Request {
                roots: vec![ObjectId::new("a")],
                target: SpaceId::new("dst"),
            },
            MissingPolicy::Ask,
        )
        .unwrap(),
    );
    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![
            Duplicate {
                source: ObjectId::new("a"),
                name: "Manual move - Project Alpha".into(),
                type_key: "task".into(),
                body: String::new(),
                values: Default::default(),
                existing: ["x", "y"]
                    .map(|id| anyherd_move::Candidate {
                        id: ObjectId::new(id),
                        body: String::new(),
                        values: Default::default(),
                    })
                    .to_vec(),
            },
        ])),
    );
    state.copy.as_mut().unwrap().action = Some(crate::copy_flow::CopyAction::Copy);
    let mut terminal = Terminal::new(TestBackend::new(80, 18)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(
        screen.contains("Type 1 to copy and press enter"),
        "{screen}"
    );
    assert!(screen.contains("c copies them anyway"), "{screen}");
}

#[test]
pub(super) fn the_chosen_action_is_the_highlighted_choice_of_the_three() {
    use crate::copy_flow::CopyAction;
    use crate::render::copy_view::choice_line;
    use ratatui::style::Modifier;

    let highlighted = |action: Option<CopyAction>| -> Vec<String> {
        choice_line(action)
            .spans
            .iter()
            .filter(|span| span.style.add_modifier.contains(Modifier::REVERSED))
            .map(|span| span.content.trim().to_owned())
            .collect()
    };
    assert_eq!(highlighted(Some(CopyAction::Copy)), ["[k] Copy"]);
    assert_eq!(
        highlighted(Some(CopyAction::MoveForGood)),
        ["[P] Move for good"]
    );
    assert!(highlighted(None).is_empty(), "nothing is chosen yet");

    let text: String = choice_line(None)
        .spans
        .iter()
        .map(|span| span.content.to_string())
        .collect();
    for label in ["[m] Move and bin", "[k] Copy", "[P] Move for good"] {
        assert!(text.contains(label), "{text}");
    }
    // The copy window is 76 columns wide, 74 inside its border.
    assert!(text.chars().count() <= 74, "{text}");
}

#[test]
pub(super) fn a_reused_file_is_a_yellow_held_row() {
    use crate::render::copy_view::reused_lines;
    use anyherd_move::ReusedFile;

    let file = ReusedFile {
        source: ObjectId::new("a"),
        name: "report.pdf".into(),
        existing: ObjectId::new("x"),
    };
    let lines = reused_lines(&[file]);

    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0].to_string(),
        "report.pdf (file): held since it already exists"
    );
    assert_eq!(lines[0].style.fg, Some(ratatui::style::Color::Yellow));
    assert!(reused_lines(&[]).is_empty());
}

#[test]
pub(super) fn a_file_duplicate_is_a_different_file_and_says_so_in_the_comparison() {
    use crate::render::copy_view::duplicate_lines;
    use anyherd_move::{Candidate, Duplicate};

    let duplicate = |type_key: &str| Duplicate {
        source: ObjectId::new("a"),
        name: "report.pdf".into(),
        type_key: type_key.into(),
        body: String::new(),
        values: Default::default(),
        existing: vec![Candidate {
            id: ObjectId::new("x"),
            body: String::new(),
            values: Default::default(),
        }],
    };
    let text = |lines: Vec<ratatui::text::Line<'static>>| -> Vec<String> {
        lines.iter().map(|line| line.to_string()).collect()
    };

    let other = text(duplicate_lines(&[duplicate("file")], false, true));
    assert!(
        other.contains(&"  report.pdf (file): 1 there".to_owned()),
        "{other:?}"
    );
    assert!(
        other.contains(&"  contents: other bytes than the moved file".to_owned()),
        "{other:?}"
    );

    let task = text(duplicate_lines(&[duplicate("task")], false, true));
    assert!(
        task.contains(&"  report.pdf (task): 1 there".to_owned()),
        "{task:?}"
    );
    assert!(
        task.iter().any(|line| line.contains("body: the same")),
        "{task:?}"
    );
}
