//! Live move of a task whose body holds a `link` block to another moved task. The
//! copy of the linking task must link to the copy, not to the original. Ignored by
//! default. Writes only to `ANYTERM_TEST_SPACE` (create) and `ANYTERM_TARGET_SPACE`
//! (copies). The probes are swept at the end. The source objects stay: deleting
//! them is milestone M6.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::{ApiKey, Backend, HttpBackend};
use anyterm_core::{ObjectId, SpaceId};
use anyterm_move::{exec, input, parse, FileLog, Record};
use serde_json::json;

use common::{live_env, Sweep, TestResult};

const VERSION: &str = "2025-11-08";

type Failure = Box<dyn std::error::Error>;

fn now() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

/// Writes a `link` block into `from`'s body that points at `to`. A block write,
/// not a property, so the link is a body link.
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

/// The plan must move both tasks, and nothing may be pending or need a fetch.
fn check_plan(plan: &anyterm_core::plan::Plan, a: &ObjectId, b: &ObjectId) {
    let moved: BTreeSet<ObjectId> = plan.to_move.iter().cloned().collect();
    assert_eq!(
        moved,
        BTreeSet::from([a.clone(), b.clone()]),
        "the body link brings b along"
    );
    assert!(plan.pending.is_empty() && plan.needs_fetch.is_empty());
}

/// The copy made of `original`, as the log records it.
fn copy_of(records: &[Record], original: &ObjectId) -> Result<ObjectId, Failure> {
    records
        .iter()
        .find_map(|record| match record {
            Record::Copy { old, new } if old == &original.to_string() => {
                Some(ObjectId::new(new.clone()))
            }
            _ => None,
        })
        .ok_or_else(|| format!("the object {original} was not copied").into())
}

/// The copy of `a` links to the copy of `b`, and not to the original `b`.
async fn check_copy_links(
    backend: &HttpBackend,
    target: &SpaceId,
    copy_a: &ObjectId,
    copy_b: &ObjectId,
    original_b: &ObjectId,
) -> TestResult {
    let node = backend
        .object_node(target, copy_a, &BTreeSet::new())
        .await?;
    assert!(
        node.refs.contains(copy_b),
        "the copy of a links to the copy of b: {:?}",
        node.refs
    );
    assert!(
        !node.refs.contains(original_b),
        "the copy of a does not link to the original b: {:?}",
        node.refs
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_body_link_to_a_moved_task_is_rewritten_to_its_copy() -> TestResult {
    if common::skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]) {
        return Ok(());
    }
    let (source, target, url, key) = live_env()?;
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone())?)?;
    let stamp = now()?;
    let name = format!("move-live-body-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], name.clone())?;

    let a = create_probe(&backend, &source, &format!("{name}-a")).await?;
    let b = create_probe(&backend, &source, &format!("{name}-b")).await?;
    add_body_link(&url, &source, &key, &a, &b).await?;
    println!("source objects: a={a} b={b}");

    // Read-only: the plan is checked before anything is written.
    let roots = vec![a.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    check_plan(&plan, &a, &b);

    let dir = std::env::temp_dir().join(format!("anyterm-live-body-{stamp}"));
    let path = dir.join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("report: {report:?}");
    assert_eq!(report.copied, 2);

    let records = parse(&std::fs::read_to_string(&path)?)?;
    assert!(
        records
            .iter()
            .any(|record| matches!(record, Record::Verify { passed: true, .. })),
        "verify passed: {records:?}"
    );
    let copy_a = copy_of(&records, &a)?;
    let copy_b = copy_of(&records, &b)?;
    check_copy_links(&backend, &target, &copy_a, &copy_b, &b).await
}
