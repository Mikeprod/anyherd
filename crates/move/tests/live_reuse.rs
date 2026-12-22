//! Live checks of reuse and of duplicate confirmation. Ignored by default. Writes
//! only to `ANYHERD_TEST_SPACE` (probes) and `ANYHERD_TARGET_SPACE` (copies); both
//! are left in place, named `move-live-reuse-<stamp>` or `move-live-dup-<stamp>`.

mod common;

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_backend::Backend;
use anyherd_core::{ObjectId, PropertyValue};
use anyherd_move::exec::{self, ExecError};
use anyherd_move::{input, FileLog};

use common::{live_backend, Sweep, TestResult};

fn stamp() -> Result<u64, Box<dyn std::error::Error>> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_second_move_of_the_same_object_reuses_the_copy() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let _sweep = Sweep::from_env(&[&source, &target], format!("move-live-reuse-{stamp}"))?;
    let properties = BTreeMap::from([("done".to_owned(), PropertyValue::Checkbox(true))]);
    let root = backend
        .create_object(
            &source,
            "task",
            &format!("move-live-reuse-{stamp}"),
            "A body that reads back the same.",
            &properties,
        )
        .await?;
    let roots: Vec<ObjectId> = vec![root.clone()];

    let mut copies = Vec::new();
    for run in 0..2 {
        let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
        let path = std::env::temp_dir().join(format!("anyherd-live-reuse-{stamp}-{run}.jsonl"));
        let mut log = FileLog::create(&path)?;
        let report = exec::run(
            &backend,
            &mut log,
            &plan,
            &roots,
            &sources,
            &[],
            stamp + run,
        )
        .await
        .map_err(|error| format!("run {run} failed: {error}"))?;
        copies.push((report.copied, report.reused));
    }
    assert_eq!(copies[0], (1, 0), "the first move copies the probe");
    assert_eq!(copies[1], (0, 1), "the second move reuses that copy");
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_same_named_object_in_the_target_is_refused_until_confirmed() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let _sweep = Sweep::from_env(&[&source, &target], format!("move-live-dup-{stamp}"))?;
    let name = format!("move-live-dup-{stamp}");
    let root = backend
        .create_object(&source, "task", &name, "The source body.", &BTreeMap::new())
        .await?;
    for body in ["First one in the target.", "Second one in the target."] {
        backend
            .create_object(&target, "task", &name, body, &BTreeMap::new())
            .await?;
    }
    let roots: Vec<ObjectId> = vec![root.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;

    let duplicates = exec::find_duplicates(&backend, &plan, &sources, &BTreeMap::new()).await?;
    assert_eq!(duplicates.len(), 1, "the probe would be a second object");
    assert_eq!(
        duplicates[0].existing.len(),
        2,
        "both same-named objects are listed"
    );

    let refused_path = std::env::temp_dir().join(format!("anyherd-live-dup-{stamp}-refused.jsonl"));
    let mut log = FileLog::create(&refused_path)?;
    let refused = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await;
    assert!(
        matches!(refused, Err(ExecError::UnconfirmedDuplicates(_))),
        "the run stops before any copy is made: {refused:?}"
    );

    let path = std::env::temp_dir().join(format!("anyherd-live-dup-{stamp}.jsonl"));
    let mut log = FileLog::create(&path)?;
    let report = exec::run_confirmed(
        &backend,
        &mut log,
        &plan,
        &roots,
        &sources,
        &[],
        std::slice::from_ref(&root),
        stamp,
    )
    .await?;
    assert_eq!(report.copied, 1);
    Ok(())
}
