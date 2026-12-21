//! Live check: can a body link (a `link` block) point at an object in another space?
//! `docs/API-NOTES.md` ("Cross-space, live", and "Default template, live" /
//! "source_object") records that a cross-space `link` block written by PATCH is refused
//! in both directions. This file re-checks that on the live API, with a same-space
//! link block as the positive control, and records what a markdown link does.
//!
//! Ignored by default. Writes only to `ANYTERM_TEST_SPACE` and `ANYTERM_TARGET_SPACE`.
//! Every object is named with the marker `body-cross-<stamp>`, and the sweep removes
//! them at the end. A stored reference is read with `object_node`, the read the planner
//! uses for outgoing links.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::{ApiKey, Backend, HttpBackend};
use anyterm_core::props::reference_keys;
use anyterm_core::{ObjectId, SpaceId};
use common::{live_env, Sweep, TestResult};
use serde_json::json;

const VERSION: &str = "2025-11-08";

type Failure = Box<dyn std::error::Error>;

fn stamp() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

async fn linked_object(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
) -> Result<ObjectId, Failure> {
    Ok(backend
        .create_object(space, "task", name, "Probe body", &BTreeMap::new())
        .await?)
}

async fn holder(backend: &HttpBackend, space: &SpaceId, name: &str) -> Result<ObjectId, Failure> {
    Ok(backend
        .create_object(space, "task", name, "Holder body", &BTreeMap::new())
        .await?)
}

/// The outgoing references of `id`, as the planner reads them.
async fn stored_refs(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
) -> Result<Vec<ObjectId>, Failure> {
    let defs = backend.properties(space).await?;
    let keys: BTreeSet<String> = reference_keys(&defs);
    Ok(backend.object_node(space, id, &keys).await?.refs)
}

/// Writes a `link` block into `from` (in `from_space`) that points at `to`. Returns the
/// HTTP status and the response text, so a refusal can be read.
async fn patch_link_block(
    url: &str,
    key: &str,
    from_space: &SpaceId,
    from: &ObjectId,
    to: &ObjectId,
) -> Result<(u16, String), Failure> {
    let body = json!({ "ops": [
        { "op": "insert_blocks", "blocks": [ { "type": "link", "object_id": to.as_str() } ] }
    ]});
    let response = reqwest::Client::new()
        .patch(format!("{url}/v2/spaces/{from_space}/objects/{from}"))
        .bearer_auth(key)
        .header("Anytype-Version", VERSION)
        .json(&body)
        .send()
        .await?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    Ok((status, text))
}

fn backend_for(url: &str, key: &str) -> Result<HttpBackend, Failure> {
    Ok(HttpBackend::new(url, VERSION, &ApiKey::new(key)?)?)
}

/// Positive control: a link block to an object in the same space is written and stored.
/// If this fails, the reading in the other tests means nothing.
#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn control_a_link_block_within_one_space_is_stored() -> TestResult {
    if common::skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]) {
        return Ok(());
    }
    let (source, target, url, key) = live_env()?;
    let backend = backend_for(&url, &key)?;
    let marker = format!("body-cross-{}", stamp()?);
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let linked = linked_object(&backend, &source, &format!("{marker}-linked")).await?;
    let from = holder(&backend, &source, &format!("{marker}-holder")).await?;
    let (status, text) = patch_link_block(&url, &key, &source, &from, &linked).await?;
    println!("same-space PATCH: {status} {text}");
    assert!(
        (200..300).contains(&status),
        "the same-space link block is written: {status} {text}"
    );
    let refs = stored_refs(&backend, &source, &from).await?;
    println!("same-space refs: {refs:?}");
    assert!(
        refs.contains(&linked),
        "the link block is a stored reference"
    );
    Ok(())
}

/// The claim to test: a copy in the target keeps a link block to an object in the source.
/// Expected from the API notes: refused (400, "link object ... not in this space").
#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_link_block_from_the_target_to_the_source_is_refused() -> TestResult {
    if common::skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]) {
        return Ok(());
    }
    let (source, target, url, key) = live_env()?;
    let backend = backend_for(&url, &key)?;
    let marker = format!("body-cross-{}", stamp()?);
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let linked = linked_object(&backend, &source, &format!("{marker}-linked")).await?;
    let from = holder(&backend, &target, &format!("{marker}-holder")).await?;
    let (status, text) = patch_link_block(&url, &key, &target, &from, &linked).await?;
    println!("target -> source PATCH: {status} {text}");
    let refs = stored_refs(&backend, &target, &from).await?;
    println!("target -> source refs after the refusal: {refs:?}");
    assert!(
        !(200..300).contains(&status),
        "a link block from the target to the source is refused: {status} {text}"
    );
    assert!(!refs.contains(&linked), "nothing was stored");
    Ok(())
}

/// The reverse: a holder in the source with a link block to an object in the target.
#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_link_block_from_the_source_to_the_target_is_refused() -> TestResult {
    if common::skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]) {
        return Ok(());
    }
    let (source, target, url, key) = live_env()?;
    let backend = backend_for(&url, &key)?;
    let marker = format!("body-cross-{}", stamp()?);
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let linked = linked_object(&backend, &target, &format!("{marker}-linked")).await?;
    let from = holder(&backend, &source, &format!("{marker}-holder")).await?;
    let (status, text) = patch_link_block(&url, &key, &source, &from, &linked).await?;
    println!("source -> target PATCH: {status} {text}");
    let refs = stored_refs(&backend, &source, &from).await?;
    println!("source -> target refs after the refusal: {refs:?}");
    assert!(
        !(200..300).contains(&status),
        "a link block from the source to the target is refused: {status} {text}"
    );
    assert!(!refs.contains(&linked), "nothing was stored");
    Ok(())
}
