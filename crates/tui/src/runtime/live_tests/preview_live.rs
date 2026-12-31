use super::*;

use anyherd_backend::Backend;

use anyherd_core::SpaceId;

use anyherd_backend::{ApiKey, HttpBackend};

use super::load_detail;

fn names(related: &[crate::state::Related]) -> Vec<&str> {
    related.iter().map(|object| object.name.as_str()).collect()
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
pub(super) async fn the_preview_finds_a_mention_in_another_opened_space() {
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
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone()).unwrap()).unwrap();
    let (source_id, target_id) = (SpaceId::new(source.clone()), SpaceId::new(target.clone()));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let far = backend
        .create_object(
            &source_id,
            "task",
            &format!("mention-live-{stamp}-far"),
            "",
            &std::collections::BTreeMap::new(),
        )
        .await
        .unwrap();
    let holder = backend
        .create_object(
            &target_id,
            "task",
            &format!("mention-live-{stamp}-holder"),
            &anyherd_core::mention::markup(&far, "Far object"),
            &std::collections::BTreeMap::new(),
        )
        .await
        .unwrap();

    // Without the opened spaces the name is unknown; with the source opened it is found.
    let source_label = source_space_name();
    let alone = load_detail(&backend, &target_id, &holder, &[]).await;
    let found = load_detail(
        &backend,
        &target_id,
        &holder,
        &[(source_id.clone(), source_label.clone())],
    )
    .await;
    // The probes go before any check, so a failed check leaves nothing behind.
    let client = reqwest::Client::new();
    delete_probe(&client, &url, &target, &key, &holder).await;
    delete_probe(&client, &url, &source, &key, &far).await;
    check_mention_preview(alone.unwrap(), found.unwrap(), stamp, &source_label);
}

/// The name of the source scratch space, as `scripts/live/probe_anytype.py` finds it.
fn source_space_name() -> String {
    std::env::var("ANYHERD_TEST_SPACE_NAME").unwrap_or_else(|_| "anyherd-test-source".into())
}

/// The far object is named in the preview only when its space is opened, and the
/// mention's text stays in the body, in italics, with the space it is in.
fn check_mention_preview(
    alone: crate::state::Detail,
    found: crate::state::Detail,
    stamp: u64,
    source_label: &str,
) {
    println!("alone: {:?}  found: {:?}", alone.links, found.links);
    assert_eq!(names(&alone.links), ["(not in the spaces opened)"]);
    assert_eq!(
        names(&found.links),
        [format!("mention-live-{stamp}-far (in {source_label})")]
    );
    assert!(
        alone
            .body
            .contains("*Far object (not in the spaces opened)*"),
        "{}",
        alone.body
    );
    assert!(
        found
            .body
            .contains(&format!("*Far object (in {source_label})*")),
        "{}",
        found.body
    );
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE; needs a running Anytype"]
pub(super) async fn the_preview_names_links_and_backlinks() {
    if super::helpers::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return;
    }
    let [space, key] = require_env(["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]);
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let client = reqwest::Client::new();
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone()).unwrap()).unwrap();
    let space_id = SpaceId::new(space.clone());

    let from = create_probe(&client, &url, &space, &key, "preview probe from").await;
    let to = create_probe(&client, &url, &space, &key, "preview probe to").await;
    backend
        .set_references(
            &space_id,
            &from,
            "linked_projects",
            std::slice::from_ref(&to),
        )
        .await
        .unwrap();

    let outgoing = load_detail(&backend, &space_id, &from, &[]).await;
    let incoming = load_detail(&backend, &space_id, &to, &[]).await;
    for id in [&from, &to] {
        delete_probe(&client, &url, &space, &key, id).await;
    }
    let outgoing = outgoing.unwrap();
    let incoming = incoming.unwrap();
    assert_eq!(outgoing.links.len(), 1);
    assert_eq!(outgoing.links[0].name, "preview probe to");
    assert_eq!(outgoing.links[0].id, to);
    assert!(outgoing.type_id.is_some(), "the type id was not read");
    assert!(outgoing
        .property_keys
        .contains(&"linked_projects".to_string()));
    assert!(outgoing.backlinks.is_empty());
    assert_eq!(incoming.backlinks.len(), 1);
    assert_eq!(incoming.backlinks[0].name, "preview probe from");
    assert_eq!(incoming.backlinks[0].id, from);
    assert!(incoming.links.is_empty());
}
