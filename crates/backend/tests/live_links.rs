//! Live check of outgoing links against a running Anytype instance. It writes,
//! but only inside the space named by `ANYTERM_TEST_SPACE` (CLAUDE.md rule 1).
//!
//! Run only when asked:
//!     cargo test -p anyterm-backend --test `live_links` -- --ignored --nocapture
//!
//! Needs `ANYTERM_API_KEY` and `ANYTERM_TEST_SPACE`. Without them the test is skipped if it is unset. It creates two `task` probes, links the first to the second through a property
//! and a body block, reads both back through `object_node`, then archives and
//! deletes them permanently.

mod common;
use common::skip_unless_set;
use std::collections::BTreeSet;

use anyterm_backend::{ApiKey, Backend, HttpBackend};
use anyterm_core::props::reference_keys;
use anyterm_core::{ObjectId, SpaceId};
use serde_json::{json, Value};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const VERSION: &str = "2025-11-08";

/// Fails, naming the first variable that is unset.
fn env_config() -> Result<(String, String, String), String> {
    let space = required("ANYTERM_TEST_SPACE")?;
    let key = required("ANYTERM_API_KEY")?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    Ok((url, space, key))
}

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .map_err(|_| format!("{name} is unset: load the live environment, see docs/LIVE-TESTS.md"))
}

async fn create_probe(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
    name: &str,
) -> Result<ObjectId, Box<dyn std::error::Error>> {
    let body = json!({ "type": "task", "name": name, "template": "none" });
    let response: Value = client
        .post(format!("{url}/v2/spaces/{space}/objects"))
        .bearer_auth(key)
        .header("Anytype-Version", VERSION)
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let id = response["id"]
        .as_str()
        .ok_or("the create reply has no object id")?;
    Ok(ObjectId::new(id))
}

/// Links `from` to `to` twice in one edit: a property and a body `link` block.
async fn link(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
    from: &ObjectId,
    to: &ObjectId,
) -> TestResult {
    let body = json!({ "ops": [
        { "op": "set_properties", "set": { "linked_projects": [to.as_str()] } },
        { "op": "insert_blocks", "blocks": [ { "type": "link", "object_id": to.as_str() } ] }
    ]});
    client
        .patch(format!("{url}/v2/spaces/{space}/objects/{from}"))
        .bearer_auth(key)
        .header("Anytype-Version", VERSION)
        .json(&body)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

/// Archives the probe, then deletes it permanently, so it does not stay in the
/// Bin. The API allows the permanent delete because this key created the object.
async fn archive(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
    id: &ObjectId,
) -> TestResult {
    for suffix in ["", "?permanent=true"] {
        client
            .delete(format!("{url}/v2/spaces/{space}/objects/{id}{suffix}"))
            .bearer_auth(key)
            .header("Anytype-Version", VERSION)
            .send()
            .await?
            .error_for_status()?;
    }
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE; needs a running Anytype"]
async fn outgoing_links_round_trip_in_the_scratch_space() -> TestResult {
    if skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (url, space, key) = env_config()?;
    let client = reqwest::Client::new();
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone())?)?;
    let scratch = SpaceId::new(space.clone());

    let from = create_probe(&client, &url, &space, &key, "anyterm links probe a").await?;
    let to = create_probe(&client, &url, &space, &key, "anyterm links probe b").await?;
    println!("probes: {from} -> {to} in space {space}");

    let result = exercise(&client, &url, &space, &key, &backend, &scratch, &from, &to).await;

    // Archive both even when a check above failed; the result is reported below.
    let archived_from = archive(&client, &url, &space, &key, &from).await;
    let archived_to = archive(&client, &url, &space, &key, &to).await;
    println!("archived probes {from} and {to}");
    archived_from?;
    archived_to?;
    result?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn exercise(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
    backend: &HttpBackend,
    scratch: &SpaceId,
    from: &ObjectId,
    to: &ObjectId,
) -> Result<(), String> {
    link(client, url, space, key, from, to)
        .await
        .map_err(|error| error.to_string())?;

    let defs = backend
        .properties(scratch)
        .await
        .map_err(|e| e.to_string())?;
    let keys: BTreeSet<String> = reference_keys(&defs);

    let node_from = backend
        .object_node(scratch, from, &keys)
        .await
        .map_err(|e| e.to_string())?;
    println!(
        "node {from}: type {} refs {:?}",
        node_from.type_key, node_from.refs
    );
    if node_from.refs != vec![to.clone()] {
        return Err(format!("expected refs [{to}], got {:?}", node_from.refs));
    }
    if node_from.type_key != "task" {
        return Err(format!("expected type task, got {}", node_from.type_key));
    }

    // The target points back only through `backlinks`, which must not count as outgoing.
    let node_to = backend
        .object_node(scratch, to, &keys)
        .await
        .map_err(|e| e.to_string())?;
    println!("node {to}: refs {:?}", node_to.refs);
    if !node_to.refs.is_empty() {
        return Err(format!(
            "the target should have no outgoing refs, got {:?}",
            node_to.refs
        ));
    }
    Ok(())
}
