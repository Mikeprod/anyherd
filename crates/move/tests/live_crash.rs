//! Live checks of crash recovery (DESIGN.md section 7, "Move log"). A crash between
//! `copy_intent` and `copy` leaves a copy the log cannot name. The next run adopts
//! the one matching object, or copies again when none matches. Ignored by default.
//! Writes only to `ANYHERD_TEST_SPACE` (probe) and `ANYHERD_TARGET_SPACE` (the
//! object a crashed create would leave); both are named `move-live-crash-<stamp>`
//! and swept by `Sweep`.

mod common;

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_backend::Backend;
use anyherd_core::ObjectId;
use anyherd_move::exec::{self, ExecError};
use anyherd_move::{input, parse, FileLog, Record};

use common::{live_backend, Sweep, TestResult};

type Failure = Box<dyn std::error::Error>;

fn now() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn an_unlogged_copy_is_adopted_when_one_object_matches() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now()?;
    let name = format!("move-live-crash-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], name.clone())?;
    let root: ObjectId = backend
        .create_object(&source, "task", &name, "The source body.", &BTreeMap::new())
        .await?;
    // The intent's time comes before the crash, which leaves the object behind.
    let intent_at = now()?;
    let planted = backend
        .create_object(&target, "task", &name, "The source body.", &BTreeMap::new())
        .await?;
    let roots = vec![root.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    let records = vec![Record::CopyIntent {
        old: root.to_string(),
        type_key: "task".into(),
        at: intent_at,
    }];

    let path = std::env::temp_dir().join(format!("anyherd-live-crash-{stamp}.jsonl"));
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &records, stamp).await?;
    assert_eq!(report.adopted, 1, "the crashed copy is adopted");
    assert_eq!(report.copied, 0, "nothing is created");

    // Counted by name, not through the duplicate check: the planted object equals
    // the copy, so the executor reuses it rather than listing it as a duplicate.
    let same_named = backend
        .objects(&target, Some("task"))
        .await?
        .iter()
        .filter(|object| object.name == name)
        .count();
    assert_eq!(same_named, 1, "the run wrote no second copy");
    let written = parse(&std::fs::read_to_string(&path)?)?;
    assert!(
        written.contains(&Record::Adopted {
            old: root.to_string(),
            new: planted.to_string(),
        }),
        "the adoption is logged: {written:?}"
    );
    assert!(
        !written
            .iter()
            .any(|record| matches!(record, Record::Copy { .. } | Record::CopyIntent { .. })),
        "no copy record is written for the adopted object"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn an_unlogged_copy_with_no_match_is_copied_again() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now()?;
    let name = format!("move-live-crash-none-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], name.clone())?;
    let root: ObjectId = backend
        .create_object(&source, "task", &name, "The source body.", &BTreeMap::new())
        .await?;
    // The create never happened: the target has no object to adopt.
    let roots = vec![root.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    let records = vec![Record::CopyIntent {
        old: root.to_string(),
        type_key: "task".into(),
        at: now()?,
    }];

    let path = std::env::temp_dir().join(format!("anyherd-live-crash-none-{stamp}.jsonl"));
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &records, stamp).await?;
    assert_eq!(report.adopted, 0);
    assert_eq!(report.copied, 1, "the object is copied again");

    let written = parse(&std::fs::read_to_string(&path)?)?;
    assert!(
        written
            .iter()
            .any(|record| matches!(record, Record::Copy { old, .. } if old == &root.to_string())),
        "the new copy is logged: {written:?}"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_second_object_of_the_same_name_is_refused_until_confirmed_after_a_crash() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now()?;
    let name = format!("move-live-crash-dup-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], name.clone())?;
    let root: ObjectId = backend
        .create_object(&source, "task", &name, "The source body.", &BTreeMap::new())
        .await?;
    // Two objects match the crashed copy: recovery cannot choose between them.
    let intent_at = now()?;
    for body in ["First one in the target.", "Second one in the target."] {
        backend
            .create_object(&target, "task", &name, body, &BTreeMap::new())
            .await?;
    }
    let roots = vec![root.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    let records = vec![Record::CopyIntent {
        old: root.to_string(),
        type_key: "task".into(),
        at: intent_at,
    }];

    let path = std::env::temp_dir().join(format!("anyherd-live-crash-dup-{stamp}.jsonl"));
    let mut log = FileLog::create(&path)?;
    let result = exec::run(&backend, &mut log, &plan, &roots, &sources, &records, stamp).await;
    assert!(
        matches!(&result, Err(ExecError::AmbiguousRecovery { old, candidates })
            if old == &root.to_string() && candidates.len() == 2),
        "the run stops and lists both objects: {result:?}"
    );
    Ok(())
}
