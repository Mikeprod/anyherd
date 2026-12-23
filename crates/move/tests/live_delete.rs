//! Live check of source deletion (DESIGN.md section 7, step 9; M6). A moved task is
//! copied, verified, and then archived into the source Bin. The copy stays in the
//! target. Ignored by default, and it is never run by the suite: it writes and
//! deletes in the scratch spaces. Writes only to `ANYHERD_TEST_SPACE` (originals)
//! and `ANYHERD_TARGET_SPACE` (copies). The originals are permanently deleted at
//! the end, so nothing stays in the scratch Bin.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_backend::{ApiKey, Backend, HttpBackend};
use anyherd_core::{ObjectId, SpaceId};
use anyherd_move::{exec, input, parse, FileLog, Record, SourceAction};
use serde_json::json;

use common::{live_env, Sweep, TestResult};

const VERSION: &str = "2025-11-08";

type Failure = Box<dyn std::error::Error>;

fn now() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

/// Writes a `link` block into `from`'s body that points at `to`.
async fn add_body_link(
    url: &str,
    space: &SpaceId,
    key: &str,
    from: &ObjectId,
    to: &ObjectId,
) -> Result<(), Failure> {
    let body = json!({ "ops": [
        { "op": "insert_blocks", "blocks": [ { "type": "link", "object_id": to.as_str() } ] }
    ]});
    reqwest::Client::new()
        .patch(format!("{url}/v2/spaces/{space}/objects/{from}"))
        .bearer_auth(key)
        .header("Anytype-Version", VERSION)
        .json(&body)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

async fn create_probe(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
) -> Result<ObjectId, Failure> {
    Ok(backend
        .create_object(space, "task", name, "Probe body", &BTreeMap::new())
        .await?)
}

/// The ids in the source Bin.
async fn archived_ids(
    backend: &HttpBackend,
    source: &SpaceId,
) -> Result<BTreeSet<ObjectId>, Failure> {
    Ok(backend
        .archived_objects(source)
        .await?
        .into_iter()
        .map(|object| object.id)
        .collect())
}

/// Both originals are reported as archived, and they are in the source Bin.
fn check_archive(
    report_deleted: &[ObjectId],
    archived: &BTreeSet<ObjectId>,
    a: &ObjectId,
    b: &ObjectId,
) {
    let deleted: BTreeSet<ObjectId> = report_deleted.iter().cloned().collect();
    assert_eq!(
        deleted,
        BTreeSet::from([a.clone(), b.clone()]),
        "both originals are archived"
    );
    assert!(
        archived.contains(a) && archived.contains(b),
        "they are in the source Bin"
    );
}

/// The log holds the delete of `a` and a passed verify.
fn check_log(path: &Path, a: &ObjectId) -> Result<(), Failure> {
    let records = parse(&std::fs::read_to_string(path)?)?;
    assert!(records
        .iter()
        .any(|record| matches!(record, Record::Delete { id, .. } if id == &a.to_string())));
    assert!(records
        .iter()
        .any(|record| matches!(record, Record::Verify { passed: true, .. })));
    Ok(())
}

#[tokio::test]
#[ignore = "writes and deletes in ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn the_originals_are_archived_after_their_copies_verify() -> TestResult {
    if common::skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
    ]) {
        return Ok(());
    }
    let (source, target, url, key) = live_env()?;
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone())?)?;
    let stamp = now()?;
    let name = format!("move-live-delete-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], name.clone())?;

    let a = create_probe(&backend, &source, &format!("{name}-a")).await?;
    let b = create_probe(&backend, &source, &format!("{name}-b")).await?;
    add_body_link(&url, &source, &key, &a, &b).await?;

    let roots = vec![a.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    let dir = std::env::temp_dir().join(format!("anyherd-live-delete-{stamp}"));
    let path = dir.join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let result = exec::run_and_delete(
        &backend,
        &mut log,
        &plan,
        &roots,
        &sources,
        &[],
        &[],
        stamp,
        SourceAction::Bin,
        &mut |_: usize, _: usize| {},
    )
    .await;

    // Read back before the originals are removed for good, and remove them even
    // when a check fails below.
    let archived = archived_ids(&backend, &source).await;
    for original in [&a, &b] {
        backend.delete_object(&source, original, true).await?;
    }

    let report = result?;
    check_archive(&report.deleted, &archived?, &a, &b);
    check_log(&path, &a)
}
