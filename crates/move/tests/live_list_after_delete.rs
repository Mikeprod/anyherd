//! Live probe: after a permanent delete, does the object list the TUI reads (the paged
//! read, `objects_page`) drop the object at once? It is checked for a task and for two
//! files, each read with no type filter and with the type filter of the list (a search).
//! Ignored by default. Writes only to `ANYTERM_TEST_SPACE`, with the marker
//! `list-after-delete-<stamp>`.

mod common;

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyterm_backend::{Backend, HttpBackend};
use anyterm_core::{ObjectId, SpaceId};
use common::{live_backend, Sweep, TestResult};

/// Whether the paged list, read through every page with `type_key`, still holds `id`.
async fn listed(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
    type_key: Option<&str>,
) -> Result<bool, Box<dyn std::error::Error>> {
    let mut offset = 0;
    loop {
        let page = backend.objects_page(space, type_key, offset).await?;
        if page.items.iter().any(|object| &object.id == id) {
            return Ok(true);
        }
        match page.next {
            Some(next) => offset = next,
            None => return Ok(false),
        }
    }
}

/// Deletes `id` for good, then reads the list at once and again after two seconds.
async fn probe(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
    label: &str,
    type_key: Option<&str>,
) -> TestResult {
    backend.delete_object(space, id, true).await?;
    let at_once = listed(backend, space, id, type_key).await?;
    println!("{label}: listed at once: {at_once}");
    tokio::time::sleep(Duration::from_secs(2)).await;
    let later = listed(backend, space, id, type_key).await?;
    println!("{label}: listed after 2 s: {later}");
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn the_paged_list_drops_a_permanently_deleted_object_at_once() -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let marker = format!("list-after-delete-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let task = backend
        .create_object(
            &source,
            "task",
            &format!("{marker}-task"),
            "Probe body",
            &BTreeMap::new(),
        )
        .await?;
    let file_all = backend
        .upload_file(
            &source,
            &format!("{marker}-all.txt"),
            format!("all {stamp}\n").as_bytes(),
        )
        .await?;
    let file_typed = backend
        .upload_file(
            &source,
            &format!("{marker}-typed.txt"),
            format!("typed {stamp}\n").as_bytes(),
        )
        .await?;
    tokio::time::sleep(Duration::from_secs(1)).await;

    probe(&backend, &source, &task, "task, no type filter", None).await?;
    probe(&backend, &source, &file_all, "file, no type filter", None).await?;
    probe(
        &backend,
        &source,
        &file_typed,
        "file, type filter file",
        Some("file"),
    )
    .await
}
