//! Live check of the log viewer's reading (`L`, DESIGN.md section 8). A real move writes
//! its log, the viewer lists it with its source and target, and reads it back record by
//! record. The log goes to a folder of this test, so the user's own move logs are not
//! read or changed. Ignored by default. It writes only to the scratch spaces: the task
//! is kept in the source and its copy in the target, and both are deleted for good at
//! the end.

use std::collections::BTreeMap;
use std::path::Path;

use anyherd_backend::{ApiKey, Backend, HttpBackend};
use anyherd_core::{ObjectId, SpaceId};
use anyherd_move::{exec, input, FileLog, Record, SourceAction};

use crate::runtime::logs::{list_move_logs, read_move_log};

use super::*;

/// Lists the logs in `dir` and checks the one this run wrote: its summary, and its
/// records read back in order.
fn check_viewer(dir: &Path, source: &SpaceId, target: &SpaceId) -> Result<(), String> {
    let entries = list_move_logs(dir)?;
    let [entry] = entries.as_slice() else {
        return Err(format!(
            "the viewer lists {} logs in the test folder, expected one",
            entries.len()
        ));
    };
    let summary = entry
        .summary
        .as_ref()
        .map_err(|error| format!("the viewer cannot summarise the log: {error}"))?;
    if summary.source != source.as_str() {
        return Err(format!(
            "the list shows source {:?}, expected {:?}",
            summary.source,
            source.as_str()
        ));
    }
    if summary.target.as_deref() != Some(target.as_str()) {
        return Err(format!(
            "the list shows target {:?}, expected {:?}",
            summary.target,
            target.as_str()
        ));
    }

    let records = read_move_log(&entry.path)?;
    if summary.records != records.len() {
        return Err(format!(
            "the list counts {} records, the log reads back {}",
            summary.records,
            records.len()
        ));
    }
    if !matches!(records.first(), Some(Record::Plan { .. })) {
        return Err("the first record is not the plan".to_owned());
    }
    if !records
        .iter()
        .any(|record| matches!(record, Record::Verify { passed: true, .. }))
    {
        return Err("no passing verify record was read back".to_owned());
    }
    Ok(())
}

/// Runs one copy of `task` into `target`, logging to `path`. Returns the ids the run
/// made, so the caller can delete them whatever the outcome.
async fn copy_once(
    backend: &HttpBackend,
    source: &SpaceId,
    target: &SpaceId,
    name: &str,
    stamp: u64,
    path: &Path,
    made: &mut Vec<(SpaceId, ObjectId)>,
) -> Result<(), String> {
    let task = backend
        .create_object(
            source,
            "task",
            &format!("{name}-task"),
            "Log probe body",
            &BTreeMap::new(),
        )
        .await
        .map_err(|error| format!("create the task: {error}"))?;
    made.push((source.clone(), task.clone()));
    let roots = vec![task];
    let (plan, sources) = input::build_plan(backend, source, target, &roots)
        .await
        .map_err(|error| format!("build the plan: {error}"))?;
    let mut log = FileLog::create(path).map_err(|error| format!("create the log: {error}"))?;
    let report = exec::run_and_delete(
        backend,
        &mut log,
        &plan,
        &roots,
        &sources,
        &[],
        &[],
        stamp,
        SourceAction::Keep,
        &mut |_: usize, _: usize| {},
    )
    .await
    .map_err(|error| format!("the move: {error}"))?;
    made.extend(
        report
            .copies
            .values()
            .map(|copy| (target.clone(), copy.clone())),
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes and deletes in the scratch spaces; needs a running Anytype"]
pub(super) async fn a_live_move_log_is_listed_and_read_back_by_the_viewer() {
    if super::helpers::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return;
    }
    let (url, key, source, target) = schema_env();
    let backend =
        HttpBackend::new(&url, VERSION, &ApiKey::new(key).expect("the key")).expect("the backend");
    let stamp = unix_seconds();
    let name = format!("tui-live-log-{stamp}");
    let dir = std::env::temp_dir().join(format!("anyherd-live-log-{stamp}"));
    let path = dir.join("move.jsonl");

    let mut made = Vec::new();
    let run = copy_once(&backend, &source, &target, &name, stamp, &path, &mut made).await;
    let viewed = match run {
        Ok(()) => check_viewer(&dir, &source, &target),
        Err(_) => Ok(()),
    };

    // Delete what the run made, even when a check failed; the objects were made by this key.
    let mut cleanup = Vec::new();
    for (space, id) in &made {
        if let Err(error) = backend.delete_object(space, id, true).await {
            cleanup.push(format!("{id}: {error}"));
        }
    }
    let _ = std::fs::remove_dir_all(&dir);

    run.expect("the move writes its log");
    viewed.expect("the viewer reads the log back");
    assert!(cleanup.is_empty(), "cleanup failed for {cleanup:?}");
}
