//! Live checks of files (DESIGN.md section 7, steps 3 and 9; `docs/OPEN-QUESTIONS.md` question 2). Ignored
//! by default. Each test writes only to `ANYHERD_TEST_SPACE` (the source) and
//! `ANYHERD_TARGET_SPACE` (the copies), and every object it makes carries the marker
//! `files-live-<stamp>`, so the sweep removes it at the end.
//!
//! The three tests cover what `live_kinds.rs` does not:
//! - a file that a moved task mentions moves with the task, and the task's copy
//!   mentions the file's copy (not the original);
//! - a moved file's original is archived into the source Bin after its copy verifies;
//! - the Bin backup reads the bytes of an archived file (the gap in `docs/LIVE-TESTS.md`).

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_backend::{Backend, HttpBackend};
use anyherd_core::{mention, ObjectId, SpaceId};
use anyherd_move::{backup, exec, input, FileLog, Record, SourceAction};
use common::{live_backend, Sweep, TestResult};

type Failure = Box<dyn std::error::Error>;

fn stamp() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

fn log_path(kind: &str, stamp: u64) -> PathBuf {
    std::env::temp_dir()
        .join(format!("anyherd-live-{kind}-{stamp}"))
        .join("move.jsonl")
}

/// The records of a move log.
fn records_in(path: &Path) -> Result<Vec<Record>, Failure> {
    Ok(anyherd_move::parse(&std::fs::read_to_string(path)?)?)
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

async fn upload(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
    data: &[u8],
) -> Result<ObjectId, Failure> {
    Ok(backend.upload_file(space, name, data).await?)
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_file_mentioned_by_a_task_moves_with_it_and_the_task_points_at_the_copy() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("files-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let data = format!("files live mention {stamp}\n").into_bytes();
    let file = upload(&backend, &source, &format!("{marker}-mentioned.txt"), &data).await?;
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
    let source_markdown = backend.object_markdown(&source, &root).await?;
    println!("source task reads: {source_markdown}\nfile original: {file}");
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert!(
        plan.to_move.contains(&file),
        "the mentioned file is moved with the task"
    );

    let path = log_path("file-mention", stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("file mention report: {report:?}, log: {}", path.display());

    assert_eq!(report.copied, 2, "the file and the task");
    let copies = copies_in(&path)?;
    let file_copy = ObjectId::new(copies[file.as_str()].clone());
    let root_copy = ObjectId::new(copies[root.as_str()].clone());

    let read = backend.download_file(&target, &file_copy).await?;
    assert_eq!(read, data, "the file copy holds the same bytes");

    let copied_markdown = backend.object_markdown(&target, &root_copy).await?;
    assert!(
        copied_markdown.contains(file_copy.as_str()),
        "the task copy mentions the file copy"
    );
    assert!(
        !copied_markdown.contains(file.as_str()),
        "the task copy does not mention the original file; it reads: {copied_markdown}"
    );
    assert!(verified(&path)?, "the run logs a passed verify");
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_moved_file_original_is_archived_after_its_copy_verifies() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("files-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let data = format!("files live archive {stamp}\n").into_bytes();
    let file = upload(&backend, &source, &format!("{marker}-archived.txt"), &data).await?;

    let roots = vec![file.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    let path = log_path("file-archive", stamp);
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

    // Read back, then remove the original for good, even when a check fails below.
    // The object list and the Bin list leave out files, so ask about this file by id.
    let archived = backend.object_archived(&source, &file).await;
    let copy = copies_in(&path)?.remove(file.as_str()).map(ObjectId::new);
    let copied = match &copy {
        Some(copy) => backend.download_file(&target, copy).await.ok(),
        None => None,
    };
    backend.delete_object(&source, &file, true).await?;

    let report = result?;
    assert!(report.deleted.contains(&file), "the original is archived");
    assert!(archived?, "the original is in the source Bin");
    assert_eq!(
        copied,
        Some(data),
        "the copy in the target holds the same bytes"
    );
    assert!(verified(&path)?, "the run logs a passed verify");
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn the_bin_backup_of_an_archived_file_holds_its_bytes() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("files-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let data = format!("files live bin backup {stamp}\n").into_bytes();
    let file = upload(&backend, &source, &format!("{marker}-bin.txt"), &data).await?;
    backend.delete_object(&source, &file, false).await?;

    let folder = std::env::temp_dir().join(format!("anyherd-live-files-bin-{stamp}"));
    let path = backup::bin_backup_path(&folder, stamp, &source);
    let result =
        backup::write_bin(&backend, &source, std::slice::from_ref(&file), &path, stamp).await;
    backend.delete_object(&source, &file, true).await?;
    result?;

    let stem = path
        .file_stem()
        .ok_or("the backup file has no name")?
        .to_string_lossy()
        .into_owned();
    let folder_of_backup = path.parent().ok_or("the backup has no folder")?;
    let bytes = std::fs::read(folder_of_backup.join(format!("{stem}.files")).join("0.bin"))?;
    assert_eq!(bytes, data, "the backup holds the archived file's bytes");
    let _ = std::fs::remove_dir_all(&folder);
    Ok(())
}
