use super::*;

use anyherd_core::plan::{Graph, MissingPolicy, Node, Request, Via};

use anyherd_core::{ObjectId, SpaceId};

use crossterm::event::{KeyCode, KeyEvent};

use crate::state::AppState;

use crossterm::event::KeyModifiers;
mod answer_tests;
mod cursor_tests;
mod fetch_tests;
mod plan_tests;
mod reason_tests;

fn oid(s: &str) -> ObjectId {
    ObjectId::new(s)
}

fn node(id: &str, space: &str, refs: &[&str]) -> Node {
    Node {
        id: oid(id),
        space: SpaceId::new(space),
        name: id.to_owned(),
        type_key: "note".to_owned(),
        refs: refs.iter().map(|r| oid(r)).collect(),
    }
}

fn graph(nodes: Vec<Node>) -> Graph {
    let mut g = Graph::new();
    for n in nodes {
        g.insert(n);
    }
    g
}

fn request(roots: &[&str]) -> Request {
    Request {
        roots: roots.iter().map(|r| oid(r)).collect(),
        target: SpaceId::new("target"),
    }
}

fn open(nodes: Vec<Node>, roots: &[&str]) -> Review {
    Review::open(graph(nodes), request(roots), MissingPolicy::Ask).expect("valid request")
}

/// Like `open`, with the mention-only targets of each object set.
fn open_with_mentions(nodes: Vec<Node>, roots: &[&str], mentions: &[(&str, &[&str])]) -> Review {
    let mut g = graph(nodes);
    for (from, targets) in mentions {
        g.set_links(oid(from), targets.iter().map(|t| (oid(t), Via::Mention)));
    }
    Review::open(g, request(roots), MissingPolicy::Ask).expect("valid request")
}

fn row_ids(review: &Review) -> Vec<String> {
    review
        .rows()
        .into_iter()
        .map(|r| r.id.to_string())
        .collect()
}

fn press(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

fn state_with(review: Review) -> AppState {
    let mut state = AppState::new();
    state.review = Some(review);
    state
}
