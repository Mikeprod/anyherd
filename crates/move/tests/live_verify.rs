//! Live check of the content verify (DESIGN.md section 7, step 8). A task with
//! a body and a checked box is copied. The verify reads the copy back and compares its
//! name, property values and body. It must pass on what the API really stores: a false
//! mismatch would stop every real move. Ignored by default. It writes only to
//! `ANYHERD_TEST_SPACE` (the original, kept) and `ANYHERD_TARGET_SPACE` (the copy), and
//! the sweep removes what it made.

mod common;

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_backend::{ApiKey, Backend, HttpBackend};
use anyherd_core::{ObjectId, PropertyValue, SpaceId};
use anyherd_move::{exec, input, parse, FileLog, Record, SourceAction};

use common::{live_env, Sweep, TestResult};

const VERSION: &str = "2025-11-08";
const BODY: &str = "Verify body, first line.\n\nSecond paragraph.";

type Failure = Box<dyn std::error::Error>;

fn now() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

/// Creates a task with a body and a checked box in `source`, and moves it into `target`
/// with its log at `path`. Returns the task and its copy. The verify runs inside the
/// move: a mismatch makes the run fail with its detail, before the original is kept.
async fn move_task(
    backend: &HttpBackend,
    source: &SpaceId,
    target: &SpaceId,
    name: &str,
    stamp: u64,
    path: &Path,
) -> Result<(ObjectId, ObjectId), Failure> {
    let properties = BTreeMap::from([("done".to_owned(), PropertyValue::Checkbox(true))]);
    let task = backend
        .create_object(source, "task", &format!("{name}-task"), BODY, &properties)
        .await?;
    let roots = vec![task.clone()];
    let (plan, sources) = input::build_plan(backend, source, target, &roots).await?;
    let mut log = FileLog::create(path)?;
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
    .await?;
    let copy = report
        .copies
        .get(&task)
        .ok_or("the task has no copy")?
        .clone();
    Ok((task, copy))
}

#[tokio::test]
#[ignore = "writes and deletes in ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_copy_with_its_body_and_a_checked_box_passes_the_content_verify() -> TestResult {
    if common::skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
    ]) {
        return Ok(());
    }
    let (source, target, url, key) = live_env()?;
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key)?)?;
    let stamp = now()?;
    let name = format!("move-live-verify-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], name.clone())?;
    let dir = std::env::temp_dir().join(format!("anyherd-live-verify-{stamp}"));
    let path = dir.join("move.jsonl");

    let (_task, copy) = move_task(&backend, &source, &target, &name, stamp, &path).await?;

    let stored = backend.object_properties(&target, &copy).await?;
    assert_eq!(
        stored.get("done"),
        Some(&PropertyValue::Checkbox(true)),
        "the checked box is on the copy"
    );
    let markdown = backend.object_markdown(&target, &copy).await?;
    assert!(
        markdown.contains("Second paragraph."),
        "the body is on the copy: {markdown}"
    );

    let records = parse(&std::fs::read_to_string(&path)?)?;
    assert!(
        records
            .iter()
            .any(|record| matches!(record, Record::Verify { passed: true, .. })),
        "the log records a passing verify"
    );
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
