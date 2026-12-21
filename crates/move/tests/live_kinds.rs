//! Live copies of a file, a collection and a query from the source scratch space to
//! the target scratch space (DESIGN.md section 7, steps 3, 5 and 6). Ignored by
//! default. Writes only to `ANYTERM_TEST_SPACE` and `ANYTERM_TARGET_SPACE`, and every
//! object made here carries a marker name, so the sweep removes it at the end.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::{Backend, HttpBackend};
use anyterm_core::{ObjectId, PropertyValue, SpaceId};
use anyterm_move::{exec, input, FileLog, Record};
use common::{live_backend, Sweep, TestResult};
use serde_json::json;

type Failure = Box<dyn std::error::Error>;

fn stamp() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

fn log_path(kind: &str, stamp: u64) -> PathBuf {
    std::env::temp_dir()
        .join(format!("anyterm-live-{kind}-{stamp}"))
        .join("move.jsonl")
}

/// The records of a move log.
fn records_in(path: &Path) -> Result<Vec<Record>, Failure> {
    Ok(anyterm_move::parse(&std::fs::read_to_string(path)?)?)
}

/// The new id of each copy the log records, by the source id it came from.
fn copies_in(path: &Path) -> Result<BTreeMap<String, String>, Failure> {
    Ok(records_in(path)?
        .into_iter()
        .filter_map(|record| match record {
            Record::Copy { old, new } => Some((old, new)),
            _ => None,
        })
        .collect())
}

fn verified(path: &Path) -> Result<bool, Failure> {
    Ok(records_in(path)?
        .iter()
        .any(|record| matches!(record, Record::Verify { passed: true, .. })))
}

async fn create_task(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
) -> Result<ObjectId, Failure> {
    let properties = BTreeMap::from([("done".to_owned(), PropertyValue::Checkbox(false))]);
    Ok(backend
        .create_object(space, "task", name, "Kinds probe body", &properties)
        .await?)
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_file_is_copied_with_the_same_bytes() -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("kinds-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let data = format!("live file probe {stamp}\n").into_bytes();
    let file = backend
        .upload_file(&source, &format!("{marker}-file.txt"), &data)
        .await?;

    let roots = vec![file.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert_eq!(plan.to_move.len(), 1, "the file is the only moved object");

    let path = log_path("file", stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("file report: {report:?}, log: {}", path.display());

    assert_eq!(report.copied, 1);
    let copy = copies_in(&path)?
        .remove(file.as_str())
        .ok_or("the log records the copy")?;
    let read = backend.download_file(&target, &ObjectId::new(copy)).await?;
    assert_eq!(read, data, "the copy holds the same bytes");
    assert!(verified(&path)?, "the run logs a passed verify");
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_collection_is_copied_with_its_items_in_their_order() -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("kinds-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let first = create_task(&backend, &source, &format!("{marker}-a")).await?;
    let second = create_task(&backend, &source, &format!("{marker}-b")).await?;
    // The stored order is second, then first, so an order check can fail.
    let collection = backend
        .create_collection(
            &source,
            &format!("{marker}-set"),
            &[second.clone(), first.clone()],
        )
        .await?;

    let roots = vec![collection.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert_eq!(plan.to_move.len(), 3, "the collection and its two items");

    let path = log_path("collection", stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("collection report: {report:?}, log: {}", path.display());

    assert_eq!(report.copied, 3);
    let copies = copies_in(&path)?;
    let copy_collection = copies
        .get(collection.as_str())
        .ok_or("the log records the collection copy")?;
    let items = backend
        .collection_items(&target, &ObjectId::new(copy_collection))
        .await?;
    let expected = [
        ObjectId::new(copies[second.as_str()].clone()),
        ObjectId::new(copies[first.as_str()].clone()),
    ];
    assert_eq!(
        items, expected,
        "the copy holds its items in the source order"
    );
    assert!(verified(&path)?, "the run logs a passed verify");
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_query_is_copied_with_its_type_and_filters() -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("kinds-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let filters = vec![json!({ "property": "done", "condition": "equal", "value": false })];
    let query = backend
        .create_query(&source, &format!("{marker}-query"), "task", &filters)
        .await?;

    let roots = vec![query.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert_eq!(plan.to_move.len(), 1, "the query is the only moved object");

    let path = log_path("query", stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("query report: {report:?}, log: {}", path.display());

    assert_eq!(report.copied, 1);
    let copy = copies_in(&path)?
        .remove(query.as_str())
        .ok_or("the log records the copy")?;
    let original = backend.query_definition(&source, &query).await?;
    let copied = backend
        .query_definition(&target, &ObjectId::new(copy))
        .await?;
    assert_eq!(
        copied, original,
        "the copy lists the same type with the same filters"
    );
    assert_eq!(copied.type_key, "task");
    assert!(verified(&path)?, "the run logs a passed verify");
    Ok(())
}
