//! Live property-write check against a running Anytype instance. It writes,
//! but only inside the space named by `ANYTERM_TEST_SPACE` (CLAUDE.md rule 1).
//!
//! Run only when asked:
//!     cargo test -p anyterm-backend --test `live_write` -- --ignored --nocapture
//!
//! Needs `ANYTERM_API_KEY` and `ANYTERM_TEST_SPACE`. Without them the test is skipped if it is unset. It creates one probe object of type `task`, sets properties on it, reads them
//! back, then archives and deletes it permanently, so nothing stays in the Bin.

mod common;
use anyterm_backend::{ApiKey, Backend, HttpBackend};
use anyterm_core::{ObjectId, PropertyValue, SpaceId};
use common::skip_unless_set;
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

/// Creates the probe object with the test client. The backend trait has no
/// create call, so the test does the one request itself.
async fn create_probe(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
) -> Result<ObjectId, Box<dyn std::error::Error>> {
    let body = json!({ "type": "task", "name": "anyterm m3 write probe", "template": "none" });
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
async fn property_writes_round_trip_in_the_scratch_space() -> TestResult {
    if skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (url, space, key) = env_config()?;
    let client = reqwest::Client::new();
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone())?)?;
    let scratch = SpaceId::new(space.clone());

    let id = create_probe(&client, &url, &space, &key).await?;
    println!("probe object: {id} in space {space}");

    let result = exercise(&backend, &scratch, &id).await;

    // Archive even when an assertion above failed (the result is checked below).
    let archived = archive(&client, &url, &space, &key, &id).await;
    println!("archived probe object {id}");
    archived?;
    result?;
    Ok(())
}

async fn exercise(backend: &HttpBackend, space: &SpaceId, id: &ObjectId) -> Result<(), String> {
    let defs = backend.properties(space).await.map_err(|e| e.to_string())?;
    let done = defs
        .iter()
        .find(|p| p.key == "done")
        .ok_or("no done property")?;
    let description = defs
        .iter()
        .find(|p| p.key == "description")
        .ok_or("no description")?;
    println!(
        "formats: done={} description={}",
        done.format, description.format
    );

    check_checkbox(backend, space, id).await?;
    check_description(backend, space, id).await?;
    check_number(backend, space, id, &defs).await?;
    Ok(())
}

/// Checkbox: unset, then set to true, then read back.
async fn check_checkbox(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
) -> Result<(), String> {
    let before = backend
        .object_properties(space, id)
        .await
        .map_err(|e| e.to_string())?;
    println!("before: {before:?}");
    backend
        .set_property(space, id, "done", &PropertyValue::Checkbox(true))
        .await
        .map_err(|e| e.to_string())?;
    let after = backend
        .object_properties(space, id)
        .await
        .map_err(|e| e.to_string())?;
    if after.get("done") != Some(&PropertyValue::Checkbox(true)) {
        return Err(format!("done did not read back as true: {after:?}"));
    }
    Ok(())
}

/// Text on a task (description is on the type or stored with a warning).
async fn check_description(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
) -> Result<(), String> {
    let warnings = backend
        .set_property(
            space,
            id,
            "description",
            &PropertyValue::Text("m3 probe".into()),
        )
        .await
        .map_err(|e| e.to_string())?;
    println!("description warnings: {warnings:?}");
    let after = backend
        .object_properties(space, id)
        .await
        .map_err(|e| e.to_string())?;
    if after.get("description") != Some(&PropertyValue::Text("m3 probe".into())) {
        return Err(format!("description did not read back: {after:?}"));
    }
    Ok(())
}

/// Number: pick a number property from the space and read it back.
async fn check_number(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
    defs: &[anyterm_core::props::Property],
) -> Result<(), String> {
    let number = defs
        .iter()
        .find(|p| p.format == "number")
        .ok_or("no number property in the space")?;
    let warnings = backend
        .set_property(space, id, &number.key, &PropertyValue::Number(7.0))
        .await
        .map_err(|e| e.to_string())?;
    println!("number {} warnings: {warnings:?}", number.key);
    let after = backend
        .object_properties(space, id)
        .await
        .map_err(|e| e.to_string())?;
    if after.get(&number.key) != Some(&PropertyValue::Number(7.0)) {
        return Err(format!(
            "number {} did not read back as 7: {after:?}",
            number.key
        ));
    }
    println!("final: {after:?}");
    Ok(())
}
