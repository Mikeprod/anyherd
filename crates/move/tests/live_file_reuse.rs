//! Live check of a file the target already holds with the same bytes (ADR-0037). Ignored by
//! default. It writes only to `ANYTERM_TEST_SPACE` (the source) and `ANYTERM_TARGET_SPACE`
//! (the target), and every object it makes carries the marker `file-reuse-live-<stamp>`, so
//! the sweep removes it at the end.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::Backend;
use anyterm_core::{mention, ObjectId};
use anyterm_move::{exec, input, FileLog, Record};
use common::{live_backend, Sweep, TestResult};

type Failure = Box<dyn std::error::Error>;

fn log_path(stamp: u64) -> PathBuf {
    std::env::temp_dir()
        .join(format!("anyterm-live-file-reuse-{stamp}"))
        .join("move.jsonl")
}

fn records_in(path: &Path) -> Result<Vec<Record>, Failure> {
    Ok(anyterm_move::parse(&std::fs::read_to_string(path)?)?)
}

/// The file is logged as reused, to the target's file, and not uploaded again.
fn check_reuse_logged(records: &[Record], file: &str, held: &str) -> Result<(), Failure> {
    if !records
        .iter()
        .any(|r| matches!(r, Record::Reuse { old, new } if old == file && new == held))
    {
        return Err(format!("the file is not logged as reused: {records:?}").into());
    }
    if records
        .iter()
        .any(|r| matches!(r, Record::Copy { old, .. } if old == file))
    {
        return Err(format!("the file was uploaded again: {records:?}").into());
    }
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_file_the_target_holds_with_the_same_bytes_is_reused_and_the_task_points_at_it(
) -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let marker = format!("file-reuse-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let data = format!("file reuse live {stamp}\n").into_bytes();
    let name = format!("{marker}-same.txt");
    let file = backend.upload_file(&source, &name, &data).await?;
    let held = backend.upload_file(&target, &name, &data).await?;

    let markdown = format!("Attached: {}", mention::markup(&file, "Probe file"));
    let root = backend
        .create_object(
            &source,
            "task",
            &format!("{marker}-root"),
            &markdown,
            &BTreeMap::new(),
        )
        .await?;
    let roots = vec![root.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;

    let duplicates = exec::find_duplicates(&backend, &plan, &sources, &BTreeMap::new()).await?;
    assert!(
        duplicates.iter().all(|d| d.source != file),
        "a same-bytes file is reused, not listed as a duplicate: {duplicates:?}"
    );

    let path = log_path(stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await;
    let report = report?;
    println!("report: {report:?}, log: {}", path.display());

    let records = records_in(&path)?;
    check_reuse_logged(&records, file.as_str(), held.as_str())?;

    let task_copy = records
        .iter()
        .find_map(|r| match r {
            Record::Copy { old, new } if old == root.as_str() => Some(ObjectId::new(new.clone())),
            _ => None,
        })
        .ok_or("the task was not copied")?;
    let copied_markdown = backend.object_markdown(&target, &task_copy).await?;
    assert!(
        copied_markdown.contains(held.as_str()),
        "the task copy points at the target's file: {copied_markdown}"
    );
    assert!(
        !copied_markdown.contains(file.as_str()),
        "the task copy does not point at the source file: {copied_markdown}"
    );
    Ok(())
}
