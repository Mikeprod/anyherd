use super::*;

use crate::update::ObjectFailure;

use anyterm_core::plan::{Decision, Graph, MissingPolicy, Node, Request, Via};

use anyterm_core::{ObjectId, SpaceId};

use crossterm::event::{KeyCode, KeyEvent};

use crate::review::Review;

use crate::state::AppState;

use crate::update::Cmd;

/// While reads are in flight, only Esc does anything: it cancels the setup.
pub fn on_load_key(state: &mut AppState, key: KeyEvent) {
    if key.code == KeyCode::Esc {
        state.move_load = None;
    }
}

/// A batch of nodes came back from `space`. Replies for another space are stale and ignored.
/// Marks the objects of a reply that are in the Bin, so the planner drops them.
pub fn mark_archived(state: &mut AppState, space: &SpaceId, archived: Vec<ObjectId>) {
    if let Some(load) = state.move_load.as_mut() {
        if &load.source == space {
            for id in archived {
                load.graph.mark_archived(id);
            }
        }
    }
}

/// Records, for each object read from `space`, how it links to each target. The
/// planner uses them to say why a dependency is listed, and where a Reference is valid.
pub fn mark_links(
    state: &mut AppState,
    space: &SpaceId,
    links: Vec<(ObjectId, Vec<(ObjectId, anyterm_core::plan::Via)>)>,
) {
    if let Some(load) = state.move_load.as_mut() {
        if &load.source == space {
            for (id, targets) in links {
                load.graph.set_links(id, targets);
            }
        }
    }
}

/// Objects a read of `space` did not find (`missing`, 404) or that were deleted for good
/// (`gone`, 410). A missing link target (a mention or a body link) may be in the target
/// space, so it is read there next. A gone link target is in no space: it is dropped, as
/// a body link that no space can read is. Any other missing or gone object has no
/// decision to make, so the setup stops, as a failed read does.
pub fn mark_missing(
    state: &mut AppState,
    space: &SpaceId,
    missing: Vec<ObjectId>,
    gone: Vec<ObjectId>,
    result: Result<Vec<Node>, ObjectFailure>,
) -> Result<Vec<Node>, ObjectFailure> {
    let Some(load) = state
        .move_load
        .as_mut()
        .filter(|load| &load.source == space)
    else {
        return result;
    };
    // A failed read reports no missing ids, so the loops below do nothing for it.
    let mut unresolved = Vec::new();
    for id in gone {
        if is_link_target(&load.graph, &id) {
            decide_unreadable(load, id, Decision::Drop);
        } else {
            unresolved.push(id);
        }
    }
    for id in missing {
        if is_link_target(&load.graph, &id) {
            load.checks.insert(id);
        } else {
            unresolved.push(id);
        }
    }
    if unresolved.is_empty() {
        return result;
    }
    let names: Vec<String> = unresolved.iter().map(|id| state.name_of(id)).collect();
    Err(ObjectFailure {
        object: None,
        text: format!("{} could not be read in the source space", names.join(", ")),
    })
}

/// Records an object the source cannot read, with the decision the setup makes for it.
/// The placeholder node keeps its row on screen; it has no name to show.
fn decide_unreadable(load: &mut MoveLoad, id: ObjectId, decision: Decision) {
    load.graph.insert(Node {
        id: id.clone(),
        space: load.source.clone(),
        name: String::new(),
        type_key: String::new(),
        refs: Vec::new(),
    });
    load.decisions.insert(id.clone(), decision);
    load.unreadable.insert(id);
}

/// Whether some object read so far links to `id` by a mention or a body link.
fn is_link_target(graph: &Graph, id: &ObjectId) -> bool {
    graph.nodes().any(|node| {
        let vias = graph.vias(&node.id, id);
        vias.contains(&Via::Mention) || vias.contains(&Via::BodyLink)
    })
}

/// Whether some object read so far links to `id` by a body link.
fn is_body_target(graph: &Graph, id: &ObjectId) -> bool {
    graph
        .nodes()
        .any(|node| graph.vias(&node.id, id).contains(&Via::BodyLink))
}

/// Whether `space` is the target of a move being set up, so its reply is a link check.
pub fn is_target_read(state: &AppState, space: &SpaceId) -> bool {
    state
        .move_load
        .as_ref()
        .is_some_and(|load| &load.target == space && &load.source != space)
}

/// The missing link targets came back from the target space. One found there is already
/// in place, so it is planned as such. One missing from both spaces is decided here: a
/// mention keeps a Reference, and a body link is only dropped, since its object may sit
/// in a space the API token cannot see.
pub fn on_target_loaded(
    state: &mut AppState,
    space: SpaceId,
    missing: Vec<ObjectId>,
    result: Result<Vec<Node>, ObjectFailure>,
) -> Vec<Cmd> {
    let Some(mut load) = state.move_load.take_if(|load| load.target == space) else {
        return vec![];
    };
    let nodes = match result {
        Ok(nodes) => nodes,
        Err(failure) => {
            state.notice = Some(links_notice(state, &failure));
            return vec![];
        }
    };
    for node in nodes {
        load.graph.insert(node);
    }
    for id in missing {
        // Read before the placeholder is added, since the placeholder has no links.
        let decision = if is_body_target(&load.graph, &id) {
            Decision::Drop
        } else {
            Decision::Reference
        };
        decide_unreadable(&mut load, id, decision);
    }
    advance(state, load)
}

pub fn on_nodes_loaded(
    state: &mut AppState,
    space: SpaceId,
    result: Result<Vec<Node>, ObjectFailure>,
) -> Vec<Cmd> {
    let Some(mut load) = state.move_load.take_if(|load| load.source == space) else {
        return vec![];
    };
    match result {
        Ok(nodes) => {
            for node in nodes {
                load.graph.insert(node);
            }
            advance(state, load)
        }
        Err(failure) => {
            state.notice = Some(links_notice(state, &failure));
            vec![]
        }
    }
}

/// The notice for a move's links that could not be read, naming the object when one failed.
fn links_notice(state: &AppState, failure: &ObjectFailure) -> String {
    format!(
        "could not read the links for the move{}: {}",
        state.on_object(failure.object.as_ref()),
        failure.text
    )
}

/// The source templates of the plan that have not been compared with the target yet.
/// The roots are the user's own choice, so they are not compared.
fn templates_to_match(load: &MoveLoad) -> Vec<ObjectId> {
    load.graph
        .nodes()
        .filter(|node| {
            node.type_key == "template"
                && node.space == load.source
                && !load.roots.contains(&node.id)
                && !load.templates_asked.contains(&node.id)
        })
        .map(|node| node.id.clone())
        .collect()
}

/// The templates the target already has, identical to a source template, are planned
/// as Move: the copy reuses the target's template, so the user is not asked about it.
/// A template that differs from the target's, or has no twin, stays undecided. A failed
/// check leaves every template undecided, with a notice.
pub fn on_templates_matched(
    state: &mut AppState,
    source: SpaceId,
    target: SpaceId,
    result: Result<Vec<(ObjectId, ObjectId)>, ObjectFailure>,
) -> Vec<Cmd> {
    let Some(mut load) = state
        .move_load
        .take_if(|load| load.source == source && load.target == target)
    else {
        return vec![];
    };
    match result {
        Ok(identical) => {
            for (id, twin) in identical {
                load.reuse.insert(id, twin);
            }
        }
        Err(failure) => {
            state.notice = Some(format!(
                "could not compare the templates{}: {}",
                state.on_object(failure.object.as_ref()),
                failure.text
            ));
        }
    }
    advance(state, load)
}

/// Plans with what has been read. Opens the review when nothing is missing,
/// asks for the missing objects otherwise, or stops when they cannot be read.
pub(super) fn advance(state: &mut AppState, mut load: MoveLoad) -> Vec<Cmd> {
    if let Some(cmd) = ask_for_checks(&mut load) {
        state.move_load = Some(load);
        return vec![cmd];
    }
    if let Some(cmd) = ask_for_templates(&mut load) {
        state.move_load = Some(load);
        return vec![cmd];
    }
    open_plan(state, load)
}

/// The objects the target must be checked for, read from the target space.
fn ask_for_checks(load: &mut MoveLoad) -> Option<Cmd> {
    if load.checks.is_empty() {
        return None;
    }
    let ids: Vec<ObjectId> = std::mem::take(&mut load.checks).into_iter().collect();
    load.asked.extend(ids.iter().cloned());
    Some(Cmd::ReadMoveNodes {
        space: load.target.clone(),
        ids,
    })
}

/// The source templates to compare with the target's, when any are left to compare.
fn ask_for_templates(load: &mut MoveLoad) -> Option<Cmd> {
    let templates = templates_to_match(load);
    if templates.is_empty() {
        return None;
    }
    load.templates_asked.extend(templates.iter().cloned());
    Some(Cmd::MatchTemplates {
        source: load.source.clone(),
        target: load.target.clone(),
        ids: templates,
    })
}

/// Opens the review with what has been read. Missing dependencies are asked for.
fn open_plan(state: &mut AppState, load: MoveLoad) -> Vec<Cmd> {
    let request = Request {
        roots: load.roots.clone(),
        target: load.target.clone(),
    };
    let review = match Review::open_with_reuse(
        load.graph.clone(),
        request,
        MissingPolicy::Ask,
        load.decisions.clone(),
        load.reuse.clone(),
    ) {
        Ok(review) => review.with_unreadable(load.unreadable.clone()),
        Err(error) => {
            state.notice = Some(error.to_string());
            return vec![];
        }
    };
    let needed = review.plan().needs_fetch.clone();
    if needed.is_empty() {
        return open_review_with_labels(state, &load, review);
    }
    read_missing(state, load, &needed)
}

/// Opens the review and reads the names of the objects that have none yet.
fn open_review_with_labels(state: &mut AppState, load: &MoveLoad, review: Review) -> Vec<Cmd> {
    let ids = unlabeled_ids(state, load);
    state.review = Some(review);
    if ids.is_empty() {
        return vec![];
    }
    vec![Cmd::LoadLabels {
        space: load.source.clone(),
        ids,
    }]
}

/// The graph's objects that have no name and no label yet, and are not decided.
fn unlabeled_ids(state: &AppState, load: &MoveLoad) -> Vec<ObjectId> {
    load.graph
        .nodes()
        // A decided object (a missing mention) has no name to read: skip it.
        .filter(|node| {
            node.name.is_empty()
                && !state.labels.contains_key(&node.id)
                && !load.decisions.contains_key(&node.id)
        })
        .map(|node| node.id.clone())
        .collect()
}

/// Reads the dependencies the plan needs that have not been asked for yet. When all of
/// them have been asked and none came back, the flow stops with a notice.
fn read_missing(state: &mut AppState, mut load: MoveLoad, needed: &[ObjectId]) -> Vec<Cmd> {
    let missing: Vec<ObjectId> = needed
        .iter()
        .filter(|id| !load.asked.contains(id))
        .cloned()
        .collect();
    if missing.is_empty() {
        state.notice = Some(format!(
            "{} linked object(s) could not be read in the source space; links to other spaces are not supported yet",
            needed.len()
        ));
        return vec![];
    }
    load.asked.extend(missing.iter().cloned());
    let cmd = Cmd::ReadMoveNodes {
        space: load.source.clone(),
        ids: missing,
    };
    state.move_load = Some(load);
    vec![cmd]
}

/// After an answer, the dependencies the plan now needs read in the source space. The
/// review is open, so the reply comes back through `on_review_fetched`.
pub fn fetch_for_review(state: &mut AppState) -> Vec<Cmd> {
    let Some(review) = state.review.as_mut() else {
        return vec![];
    };
    let Some(space) = review.source() else {
        return vec![];
    };
    let ids = review.ids_to_fetch();
    if ids.is_empty() {
        return vec![];
    }
    vec![Cmd::ReadMoveNodes { space, ids }]
}

/// The reply to a read `fetch_for_review` asked for. Stale replies, for another space,
/// are ignored. Reads what the plan still needs after the new objects are planned.
#[allow(clippy::too_many_arguments)]
pub fn on_review_fetched(
    state: &mut AppState,
    space: SpaceId,
    result: Result<Vec<Node>, ObjectFailure>,
    archived: Vec<ObjectId>,
    links: Vec<(ObjectId, Vec<(ObjectId, Via)>)>,
    missing: Vec<ObjectId>,
    gone: Vec<ObjectId>,
) -> Vec<Cmd> {
    let Some(review) = state.review.as_mut() else {
        return vec![];
    };
    if review.source().as_ref() != Some(&space) {
        return vec![];
    }
    match result {
        Ok(nodes) => review.add_fetched(nodes, archived, links, missing, gone),
        Err(failure) => {
            review.fetch_failed();
            state.notice = Some(links_notice(state, &failure));
            return vec![];
        }
    }
    fetch_for_review(state)
}
