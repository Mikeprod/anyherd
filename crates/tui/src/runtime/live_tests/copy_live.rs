use super::*;

use anyherd_backend::Backend;

use anyherd_core::{ObjectId, SpaceId};

use anyherd_backend::{ApiKey, HttpBackend};

use super::{copy_objects, unix_seconds};

#[tokio::test]
#[ignore = "writes a type, a property and objects to the scratch spaces; needs a running Anytype"]
pub(super) async fn the_approval_creates_the_missing_type_and_property_and_then_copies() {
    if super::helpers::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return;
    }
    let (url, key, source, target) = schema_env();
    let client = reqwest::Client::new();
    let _data = own_data_home("approval").await;
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone()).unwrap()).unwrap();
    let stamp = unix_seconds();
    let prop = format!("move_live_due_{stamp}");
    let type_key = format!("move_live_type_{stamp}");

    // Setup errors are kept as values, so the cleanup below still runs.
    let root = async {
        backend
            .create_property(&source, &prop, "date")
            .await
            .map_err(|error| error.to_string())?;
        backend
            .create_type(
                &source,
                &type_key,
                "Move live type",
                std::slice::from_ref(&anyherd_core::schema::PropertyDef::new(&prop, "date")),
                None,
            )
            .await
            .map_err(|error| error.to_string())?;
        backend
            .create_object(
                &source,
                &type_key,
                &format!("move-live-approve-{stamp}"),
                "Body",
                &std::collections::BTreeMap::new(),
            )
            .await
            .map_err(|error| error.to_string())
    }
    .await;
    let outcome = match &root {
        Ok(root) => {
            approve_then_copy(
                &backend,
                &source,
                &target,
                root,
                &[prop.clone(), type_key.clone()],
            )
            .await
        }
        Err(error) => Err(error.clone()),
    };
    if let Ok(copy) = &outcome {
        delete_probe(&client, &url, target.as_str(), &key, copy).await;
    }
    if let Ok(root) = &root {
        delete_probe(&client, &url, source.as_str(), &key, root).await;
    }
    let leaks = clean_schema(&client, &url, &key, &[&target, &source], &type_key, &prop).await;
    outcome.expect("the approval creates the type and property, then the copy runs");
    assert!(leaks.is_empty(), "schema left behind: {leaks:?}");
}

/// The clash: the same type key in both spaces, with the property in two formats, then
/// one object of that type and one plain task in the source. Returns the two objects.
async fn create_clash_fixtures(
    backend: &HttpBackend,
    source: &SpaceId,
    target: &SpaceId,
    type_key: &str,
    prop: &str,
    stamp: u64,
) -> Result<(ObjectId, ObjectId), String> {
    let none = std::collections::BTreeMap::new();
    backend
        .create_property(source, prop, "date")
        .await
        .map_err(|error| error.to_string())?;
    backend
        .create_type(
            source,
            type_key,
            "Move live clash",
            std::slice::from_ref(&anyherd_core::schema::PropertyDef::new(prop, "date")),
            None,
        )
        .await
        .map_err(|error| error.to_string())?;
    backend
        .create_property(target, prop, "text")
        .await
        .map_err(|error| error.to_string())?;
    backend
        .create_type(
            target,
            type_key,
            "Move live clash",
            std::slice::from_ref(&anyherd_core::schema::PropertyDef::new(prop, "text")),
            None,
        )
        .await
        .map_err(|error| error.to_string())?;
    let clash = backend
        .create_object(
            source,
            type_key,
            &format!("move-live-clash-{stamp}"),
            "Body",
            &none,
        )
        .await
        .map_err(|error| error.to_string())?;
    let plain = backend
        .create_object(
            source,
            "task",
            &format!("move-live-plain-{stamp}"),
            "Body",
            &none,
        )
        .await
        .map_err(|error| error.to_string())?;
    Ok((clash, plain))
}

#[tokio::test]
#[ignore = "writes a type, a property and objects to the scratch spaces; needs a running Anytype"]
pub(super) async fn a_clashing_type_is_held_out_and_the_rest_is_copied() {
    if super::helpers::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return;
    }
    let (url, key, source, target) = schema_env();
    let client = reqwest::Client::new();
    let _data = own_data_home("clash").await;
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone()).unwrap()).unwrap();
    let stamp = unix_seconds();
    let prop = format!("move_live_clash_{stamp}");
    let type_key = format!("move_live_clash_type_{stamp}");

    // Setup errors are kept as values, so the cleanup below still runs.
    let created = create_clash_fixtures(&backend, &source, &target, &type_key, &prop, stamp).await;
    let outcome = match &created {
        Ok((clash, plain)) => hold_then_copy(&backend, &source, &target, clash, plain).await,
        Err(error) => Err(error.clone()),
    };
    if let Ok((copy_plain, _)) = &outcome {
        delete_probe(&client, &url, target.as_str(), &key, copy_plain).await;
    }
    if let Ok((clash, plain)) = &created {
        delete_probe(&client, &url, source.as_str(), &key, clash).await;
        delete_probe(&client, &url, source.as_str(), &key, plain).await;
    }
    let leaks = clean_schema(&client, &url, &key, &[&target, &source], &type_key, &prop).await;
    outcome.expect("the clashing object is held out and the plain one is copied");
    assert!(leaks.is_empty(), "schema left behind: {leaks:?}");
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
pub(super) async fn the_copy_from_the_plan_writes_the_copy_and_its_log() {
    if super::helpers::skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
    ]) {
        return;
    }
    let [source, target, key] = require_env([
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
    ]);
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let client = reqwest::Client::new();
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone()).unwrap()).unwrap();
    let (source_id, target_id) = (SpaceId::new(source.clone()), SpaceId::new(target.clone()));

    let _data = own_data_home("copy").await;
    let probe = create_probe(&client, &url, &source, &key, "copy flow probe").await;
    let roots = std::slice::from_ref(&probe);
    let (plan, _) = anyherd_move::input::build_plan(&backend, &source_id, &target_id, roots)
        .await
        .unwrap();
    let (log, result) = copy_objects(
        &backend,
        &source_id,
        &plan,
        roots,
        &[],
        &Default::default(),
        unix_seconds(),
        anyherd_move::SourceAction::Keep,
        &mut |_: usize, _: usize| {},
    )
    .await;

    // Only a log this run created is read. A log name that already exists (two
    // moves in the same second, from the same source to the same target) makes
    // the run fail, and then the log at that path belongs to another run.
    let copies: Vec<ObjectId> = if result.is_ok() {
        std::fs::read_to_string(&log)
            .ok()
            .and_then(|text| anyherd_move::log::parse(&text).ok())
            .unwrap_or_default()
            .iter()
            .filter_map(|record| match record {
                anyherd_move::log::Record::Copy { new, .. } => Some(ObjectId::new(new.clone())),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };
    for id in &copies {
        delete_probe(&client, &url, &target, &key, id).await;
    }
    delete_probe(&client, &url, &source, &key, &probe).await;
    println!("move log: {log}");

    let report = result.unwrap();
    assert_eq!(report.copied, 1);
    assert_eq!(copies.len(), 1, "the log names the copy");
}
