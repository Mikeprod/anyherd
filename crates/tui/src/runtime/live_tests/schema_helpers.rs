use super::*;

use anyherd_backend::Backend;

use anyherd_core::{ObjectId, SpaceId};

use crate::state::AppState;

use anyherd_backend::HttpBackend;

use crossterm::event::KeyCode;

/// The scratch spaces and the key, for the schema checks. Panics, naming the
/// first variable that is unset.
pub(super) fn schema_env() -> (String, String, SpaceId, SpaceId) {
    let [source, target, key] = require_env([
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
    ]);
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    (url, key, SpaceId::new(source), SpaceId::new(target))
}

/// Archives a type or a property, then deletes it permanently. A key that is
/// already gone counts as deleted. Any other failure is returned, so a leak
/// shows up in the test result.
pub(super) async fn delete_schema(
    client: &reqwest::Client,
    url: &str,
    space: &SpaceId,
    key: &str,
    path: &str,
) -> Result<(), String> {
    for suffix in ["", "?permanent=true"] {
        let response = client
            .delete(format!("{url}/v2/spaces/{space}/{path}{suffix}"))
            .bearer_auth(key)
            .header("Anytype-Version", VERSION)
            .send()
            .await
            .map_err(|error| format!("{path}{suffix} in {space}: {error}"))?;
        let status = response.status();
        let gone = status == reqwest::StatusCode::NOT_FOUND || status == reqwest::StatusCode::GONE;
        if !status.is_success() && !gone {
            return Err(format!("{path}{suffix} in {space}: {status}"));
        }
    }
    Ok(())
}

/// Deletes the test type and property in each space, types first, because a
/// type lists its property. Returns every failure.
pub(super) async fn clean_schema(
    client: &reqwest::Client,
    url: &str,
    key: &str,
    spaces: &[&SpaceId],
    type_key: &str,
    prop: &str,
) -> Vec<String> {
    let mut failures = Vec::new();
    for space in spaces {
        for path in [format!("types/{type_key}"), format!("properties/{prop}")] {
            if let Err(failure) = delete_schema(client, url, space, key, &path).await {
                failures.push(failure);
            }
        }
    }
    failures
}

/// The copy the move log names for `old`.
pub(super) fn copy_of(log: &str, old: &ObjectId) -> Result<ObjectId, String> {
    let text = std::fs::read_to_string(log).map_err(|error| format!("read the log: {error}"))?;
    let records =
        anyherd_move::log::parse(&text).map_err(|error| format!("parse the log: {error}"))?;
    records
        .iter()
        .find_map(|record| match record {
            anyherd_move::log::Record::Copy { old: from, new } if from == old.as_str() => {
                Some(ObjectId::new(new.clone()))
            }
            _ => None,
        })
        .ok_or_else(|| format!("the log has no copy of {old}"))
}

/// Step 0 and the copy, through the screens: the approval lists the missing
/// property and type, the user types each key, and the copy runs.
pub(super) async fn approve_then_copy(
    backend: &HttpBackend,
    source: &SpaceId,
    target: &SpaceId,
    root: &ObjectId,
    expected: &[String],
) -> Result<ObjectId, String> {
    use crate::review::Review;
    use crate::schema_flow::{creation_names, Stage};
    use anyherd_core::plan::{Graph, MissingPolicy, Request};

    let node = backend
        .object_node(source, root, &std::collections::BTreeSet::new())
        .await
        .map_err(|error| error.to_string())?;
    let mut graph = Graph::new();
    graph.insert(anyherd_core::plan::Node {
        refs: vec![],
        ..node
    });
    let review = Review::open(
        graph,
        Request {
            roots: vec![root.clone()],
            target: target.clone(),
        },
        MissingPolicy::Ask,
    )
    .unwrap();
    let mut state = AppState::new();
    state.review = Some(review);
    press(&mut state, backend, KeyCode::Enter).await;

    let names = match state.schema.as_ref().map(|screen| &screen.stage) {
        Some(Stage::Ready { types, .. }) => creation_names(types),
        other => return Err(format!("the approval should be open, got {other:?}")),
    };
    expect_list(&names, expected)?;
    for name in &names {
        type_text(&mut state, backend, name).await;
        press(&mut state, backend, KeyCode::Enter).await;
    }
    if state.copy.is_none() {
        return Err(format!(
            "the copy should open after the approval: {:?}",
            state.notice
        ));
    }

    // `k` keeps the original: the test deletes its own objects.
    press(&mut state, backend, KeyCode::Char('k')).await;
    type_text(&mut state, backend, "1").await;
    press(&mut state, backend, KeyCode::Enter).await;
    let info = state.info.clone().unwrap_or_default();
    if !info.starts_with("copied 1") {
        return Err(format!("the copy said {info:?}, notice {:?}", state.notice));
    }
    let log = state.move_log.clone().ok_or("no move log")?;
    copy_of(&log, root)
}

pub(super) fn expect_list(found: &[String], expected: &[String]) -> Result<(), String> {
    if found == expected {
        Ok(())
    } else {
        Err(format!(
            "the approval asked for {found:?}, expected {expected:?}"
        ))
    }
}

/// Hold-out through the screens: the clashing type's object is held out, the
/// approval has nothing to create, and the plain object is copied.
pub(super) async fn hold_then_copy(
    backend: &HttpBackend,
    source: &SpaceId,
    target: &SpaceId,
    clash: &ObjectId,
    plain: &ObjectId,
) -> Result<(ObjectId, ObjectId), String> {
    use crate::review::Review;
    use anyherd_core::plan::{MissingPolicy, Request};

    let graph = hold_graph(backend, source, clash, plain).await?;
    let review = Review::open(
        graph,
        Request {
            roots: vec![clash.clone(), plain.clone()],
            target: target.clone(),
        },
        MissingPolicy::Ask,
    )
    .unwrap();
    let mut state = AppState::new();
    state.review = Some(review);
    press(&mut state, backend, KeyCode::Enter).await;
    // Nothing needs creating, so the approval is skipped and the copy opens at once.
    if state.schema.is_some() || state.copy.is_none() {
        return Err(format!(
            "nothing should need creating, so the copy should open: {:?}",
            state.notice
        ));
    }
    let copy = state
        .copy
        .as_ref()
        .ok_or_else(|| format!("the copy should open: {:?}", state.notice))?;
    if !copy.held.iter().any(|object| &object.id == clash) {
        return Err("the clashing object is not held out".into());
    }
    if copy.plan.to_move != vec![plain.clone()] {
        return Err(format!(
            "only the plain object should move, got {:?}",
            copy.plan.to_move
        ));
    }

    press(&mut state, backend, KeyCode::Char('k')).await;
    type_text(&mut state, backend, "1").await;
    press(&mut state, backend, KeyCode::Enter).await;
    let info = state.info.clone().unwrap_or_default();
    if !info.starts_with("copied 1") {
        return Err(format!("the copy said {info:?}, notice {:?}", state.notice));
    }
    let log = state.move_log.clone().ok_or("no move log")?;
    check_clash_not_copied(&log, clash)?;
    let copy_plain = copy_of(&log, plain)?;
    Ok((copy_plain, clash.clone()))
}

/// The graph of the two held-out objects, with their references cleared.
async fn hold_graph(
    backend: &HttpBackend,
    source: &SpaceId,
    clash: &ObjectId,
    plain: &ObjectId,
) -> Result<anyherd_core::plan::Graph, String> {
    let mut graph = anyherd_core::plan::Graph::new();
    for id in [clash, plain] {
        let mut node = backend
            .object_node(source, id, &std::collections::BTreeSet::new())
            .await
            .map_err(|error| error.to_string())?;
        node.refs.clear();
        graph.insert(node);
    }
    Ok(graph)
}

/// The log names no copy of the held object.
fn check_clash_not_copied(log: &str, clash: &ObjectId) -> Result<(), String> {
    let text = std::fs::read_to_string(log).map_err(|error| error.to_string())?;
    let records = anyherd_move::log::parse(&text).map_err(|error| error.to_string())?;
    let copied_clash = records.iter().any(|record| {
        matches!(record, anyherd_move::log::Record::Copy { old, .. } if old == clash.as_str())
    });
    if copied_clash {
        return Err("the held object was copied".into());
    }
    Ok(())
}
