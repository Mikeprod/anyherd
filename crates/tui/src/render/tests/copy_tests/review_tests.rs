use super::*;

use anyherd_core::{ObjectId, SpaceId};

use ratatui::{backend::TestBackend, Terminal};

#[test]
pub(super) fn the_review_labels_a_bin_object_as_not_moved() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: format!("Object {id}"),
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
    let mut state = AppState::new();
    state.review = Some(crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap());
    let mut terminal = Terminal::new(TestBackend::new(100, 16)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(screen.contains("Object b"), "{screen}");
    assert!(screen.contains("in the Bin, not moved"), "{screen}");
}

#[test]
pub(super) fn compare_shows_the_values_and_body_lines_that_differ() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};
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
            shared_line_duplicate(),
        ])),
    );
    on_key_copy(&mut state, crossterm::event::KeyCode::Char('v'));
    let mut terminal = Terminal::new(TestBackend::new(100, 40)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let screen = terminal.backend().to_string();
    assert!(screen.contains("moved vs existing 1 of 1"), "{screen}");
    assert!(screen.contains("done: moved true, there false"), "{screen}");
    assert!(screen.contains("+ First moved line."), "{screen}");
    assert!(screen.contains("- Old line."), "{screen}");
    assert!(
        !screen.contains("  - Groups Task one."),
        "shared lines are not marked: {screen}"
    );
}

/// An existing object of the same name, whose body and `done` value differ from the moved one.
fn shared_line_duplicate() -> anyherd_move::Duplicate {
    use anyherd_core::PropertyValue;
    use anyherd_move::{Candidate, Duplicate};
    use std::collections::BTreeMap;

    let moved_values = BTreeMap::from([("done".to_owned(), PropertyValue::Checkbox(true))]);
    let there_values = BTreeMap::from([("done".to_owned(), PropertyValue::Checkbox(false))]);
    Duplicate {
        source: ObjectId::new("a"),
        name: "Manual move - Project Alpha".into(),
        type_key: "task".into(),
        body: "Groups Task one.
First moved line."
            .into(),
        values: moved_values,
        existing: vec![Candidate {
            id: ObjectId::new("x"),
            body: "Groups Task one.
Old line."
                .into(),
            values: there_values,
        }],
    }
}

#[test]
pub(super) fn a_nameless_unlabelled_object_is_untitled_in_the_review_and_the_copy() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

    let node = |id: &str, name: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: name.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("a", "", &["b"]));
    graph.insert(node("b", "", &[]));
    graph.mark_archived(ObjectId::new("b"));
    let request = Request {
        roots: vec![ObjectId::new("a")],
        target: SpaceId::new("dst"),
    };
    let review = crate::review::Review::open(graph, request, MissingPolicy::Ask).unwrap();
    let mut state = AppState::new();
    state.review = Some(review);
    let mut terminal = Terminal::new(TestBackend::new(100, 20)).unwrap();
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let review_screen = terminal.backend().to_string();
    assert!(review_screen.contains("(untitled)"), "{review_screen}");
    assert!(
        !review_screen.contains("  a  "),
        "no id fallback: {review_screen}"
    );

    crate::copy_flow::open(&mut state, &[]);
    crate::copy_flow::on_duplicates(
        &mut state,
        SpaceId::new("dst"),
        Ok(crate::copy_flow::TargetChecks::duplicates(vec![])),
    );
    terminal.draw(|frame| render(frame, &state)).unwrap();
    let copy_screen = terminal.backend().to_string();
    assert!(
        copy_screen.contains("In the Bin, not copied:") && copy_screen.contains("  (untitled)"),
        "{copy_screen}"
    );
}

#[test]
pub(super) fn a_review_row_shows_why_the_dependency_is_listed() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request, Via};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("sel", &["dep", "note"]));
    graph.insert(node("dep", &[]));
    graph.insert(node("note", &[]));
    graph.set_links(
        ObjectId::new("sel"),
        [
            (
                ObjectId::new("dep"),
                Via::Property("linked_projects".into()),
            ),
            (ObjectId::new("note"), Via::Mention),
        ],
    );
    let request = Request {
        roots: vec![ObjectId::new("sel")],
        target: SpaceId::new("target"),
    };
    let review = Review::open(graph, request, MissingPolicy::Ask).expect("valid request");
    let screen: String = review_lines(&AppState::new(), &review)
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    // The row shows the answer, the reason the dependency is listed, the object that
    // links to it, and the suggestion.
    assert!(
        screen.contains("undecided") && screen.contains("move"),
        "screen was:\n{screen}"
    );
    assert!(
        screen.contains("property linked") && screen.contains("mention"),
        "screen was:\n{screen}"
    );
    assert!(
        screen.contains("Reason") && screen.contains("From"),
        "screen was:\n{screen}"
    );
}

#[test]
pub(super) fn an_undecided_template_row_says_it_has_no_default() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

    let node = |id: &str, type_key: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: type_key.into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("sel", "task", &["tpl"]));
    graph.insert(node("tpl", "template", &[]));
    let request = Request {
        roots: vec![ObjectId::new("sel")],
        target: SpaceId::new("target"),
    };
    let review = Review::open(graph, request, MissingPolicy::Ask).expect("valid request");
    let screen: String = review_lines(&AppState::new(), &review)
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(screen.contains("undecided"), "screen was:\n{screen}");
    assert!(screen.contains("none"), "screen was:\n{screen}");
}

#[test]
pub(super) fn review_greys_selected_objects_and_starts_on_the_first_undecided_one() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "note".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("sel", &["dep"]));
    graph.insert(node("dep", &[]));
    let request = Request {
        roots: vec![ObjectId::new("sel")],
        target: SpaceId::new("target"),
    };
    let review = Review::open(graph, request, MissingPolicy::Ask).expect("valid request");
    let state = AppState::new();

    let lines = review_lines(&state, &review);
    let selected = lines
        .iter()
        .find(|line| line.to_string().contains("sel"))
        .unwrap();
    let dependency = lines
        .iter()
        .find(|line| line.to_string().contains("dep"))
        .unwrap();
    assert_eq!(selected.style.fg, Some(Color::DarkGray));
    assert_ne!(dependency.style.fg, Some(Color::DarkGray));
    assert!(dependency.to_string().starts_with('>'));
    assert!(selected.to_string().starts_with(' '));
}

/// The option spans of the review's choice row, as (text, foreground colour).
fn decision_spans(review: &Review) -> Vec<(String, Option<Color>)> {
    review_lines(&AppState::new(), review)
        .into_iter()
        .find(|line| line.to_string().contains("[m] Move"))
        .expect("the review has a choice row")
        .spans
        .into_iter()
        .filter(|span| span.content.contains('['))
        .map(|span| (span.content.trim().to_owned(), span.style.fg))
        .collect()
}

fn property_dependency_review() -> Review {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request, Via};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("sel", &["dep"]));
    graph.insert(node("dep", &[]));
    graph.set_links(
        ObjectId::new("sel"),
        [(
            ObjectId::new("dep"),
            Via::Property("linked_projects".into()),
        )],
    );
    let request = Request {
        roots: vec![ObjectId::new("sel")],
        target: SpaceId::new("target"),
    };
    Review::open(graph, request, MissingPolicy::Ask).expect("valid request")
}

#[test]
pub(super) fn the_review_choice_row_highlights_the_highlighted_rows_answer() {
    use anyherd_core::plan::Decision;

    let mut review = property_dependency_review();
    review.decide(ObjectId::new("dep"), Decision::Move).unwrap();

    let spans = decision_spans(&review);
    assert_eq!(spans[0], ("[m] Move".to_owned(), Some(Color::Yellow)));
    assert_eq!(
        spans[1],
        ("[r] Reference".to_owned(), Some(Color::DarkGray))
    );
    assert_eq!(spans[2], ("[d] Drop".to_owned(), None));
}

#[test]
pub(super) fn an_undecided_row_highlights_no_choice() {
    let review = property_dependency_review();

    let spans = decision_spans(&review);
    assert!(
        spans.iter().all(|(_, fg)| *fg != Some(Color::Yellow)),
        "{spans:?}"
    );
}

#[test]
pub(super) fn a_mention_row_keeps_reference_available() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request, Via};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("sel", &["note"]));
    graph.insert(node("note", &[]));
    graph.set_links(
        ObjectId::new("sel"),
        [(ObjectId::new("note"), Via::Mention)],
    );
    let request = Request {
        roots: vec![ObjectId::new("sel")],
        target: SpaceId::new("target"),
    };
    let review = Review::open(graph, request, MissingPolicy::Ask).expect("valid request");

    let spans = decision_spans(&review);
    assert_ne!(spans[1].1, Some(Color::DarkGray), "{spans:?}");
}

#[test]
pub(super) fn the_review_type_column_shows_the_objects_pane_badge() {
    let review = property_dependency_review();
    let line = review_lines(&AppState::new(), &review)
        .into_iter()
        .find(|line| line.to_string().contains("dep"))
        .expect("the dependency has a row");
    let badge = line
        .spans
        .iter()
        .find(|span| span.content.trim() == "[T]")
        .expect("a task shows the badge [T]");
    assert_eq!(badge.style.fg, Some(Color::LightGreen));
    assert!(!line.to_string().contains("task"), "{line}");
}

#[test]
pub(super) fn a_selected_review_row_does_not_repeat_the_unselect_key() {
    let review = property_dependency_review();
    let screen: String = review_lines(&AppState::new(), &review)
        .iter()
        .map(|line| line.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(screen.contains("selected"), "{screen}");
    assert!(!screen.contains("unselects"), "{screen}");
}

#[test]
pub(super) fn the_answer_column_is_white_on_an_undecided_row() {
    use anyherd_core::plan::{Graph, MissingPolicy, Node, Request};
    use ratatui::style::Color;

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.to_owned(),
        type_key: "note".to_owned(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("sel", &["dep"]));
    graph.insert(node("dep", &[]));
    let request = Request {
        roots: vec![ObjectId::new("sel")],
        target: SpaceId::new("target"),
    };
    let review =
        crate::review::Review::open(graph, request, MissingPolicy::Ask).expect("valid request");
    let lines = review_lines(&AppState::new(), &review);
    let answer = lines
        .iter()
        .flat_map(|line| line.spans.iter())
        .find(|span| span.content.starts_with(" undecided"))
        .expect("the answer span");
    assert_eq!(answer.style.fg, Some(Color::White));
}

#[test]
pub(super) fn the_suggestion_is_a_column_shown_only_while_undecided() {
    use anyherd_core::plan::{Decision, Graph, MissingPolicy, Node, Request};

    let node = |id: &str, refs: &[&str]| Node {
        id: ObjectId::new(id),
        space: SpaceId::new("src"),
        name: id.to_owned(),
        type_key: "note".to_owned(),
        refs: refs.iter().map(|r| ObjectId::new(*r)).collect(),
    };
    let mut graph = Graph::new();
    graph.insert(node("sel", &["dep"]));
    graph.insert(node("dep", &[]));
    let request = Request {
        roots: vec![ObjectId::new("sel")],
        target: SpaceId::new("target"),
    };
    let mut review =
        crate::review::Review::open(graph, request, MissingPolicy::Ask).expect("valid request");
    let before = review_lines(&AppState::new(), &review);
    let undecided = before
        .iter()
        .find(|line| {
            line.spans
                .iter()
                .any(|span| span.content.starts_with(" undecided"))
        })
        .expect("an undecided row");
    assert!(undecided.to_string().contains("move"));
    review
        .decide(ObjectId::new("dep"), Decision::Drop)
        .expect("allowed");
    let after = review_lines(&AppState::new(), &review);
    let answered = after
        .iter()
        .find(|line| {
            line.spans
                .iter()
                .any(|span| span.content.starts_with(" drop"))
        })
        .expect("an answered row");
    assert!(!answered.to_string().contains("move"));
}
