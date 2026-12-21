//! Live move of linked tasks from the scratch space to the target scratch space.
//! Ignored by default. Writes only to `ANYTERM_TEST_SPACE` (create) and
//! `ANYTERM_TARGET_SPACE` (copies), and leaves the source objects in place:
//! deleting the source is milestone M6.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::{plan_type_creation, Backend, HttpBackend};
use anyterm_core::{ObjectId, PropertyValue, SpaceId};
use anyterm_move::{exec, input, FileLog, Record};

use common::{live_backend, Sweep, TestResult};

type Failure = Box<dyn std::error::Error>;

async fn create_task(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
) -> Result<ObjectId, Failure> {
    let properties = BTreeMap::from([
        ("done".to_owned(), PropertyValue::Checkbox(false)),
        (
            "description".to_owned(),
            PropertyValue::Text(format!("live move probe {name}")),
        ),
    ]);
    Ok(backend
        .create_object(space, "task", name, "Probe body", &properties)
        .await?)
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn moves_linked_tasks_from_the_scratch_space_to_the_target() -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let _sweep = Sweep::from_env(&[&source, &target], format!("move-live-{stamp}"))?;

    let a = create_task(&backend, &source, &format!("move-live-{stamp}-a")).await?;
    let b = create_task(&backend, &source, &format!("move-live-{stamp}-b")).await?;
    let c = create_task(&backend, &source, &format!("move-live-{stamp}-c")).await?;
    backend
        .set_references(&source, &a, "linked_projects", std::slice::from_ref(&b))
        .await?;
    println!("source objects: a={a} b={b} c={c}");

    // Read-only: the plan and its data are checked before anything is written.
    let roots = vec![a.clone(), c.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    let moved: BTreeSet<ObjectId> = plan.to_move.iter().cloned().collect();
    assert_eq!(
        moved,
        BTreeSet::from([a.clone(), b.clone(), c.clone()]),
        "the plan moves more than the probes; stop before any write"
    );
    assert!(plan.pending.is_empty() && plan.needs_fetch.is_empty());

    // Step 0: the target's task type must already match. Nothing is created here.
    let steps = plan_type_creation(&backend, &source, &target, "task").await??;
    assert!(
        steps.is_empty(),
        "step 0 would change the target: {steps:?}"
    );

    let dir = std::env::temp_dir().join(format!("anyterm-live-move-{stamp}"));
    let path = dir.join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("move log: {}", path.display());
    println!("report: {report:?}");

    let records = anyterm_move::parse(&std::fs::read_to_string(&path)?)?;
    assert!(records
        .iter()
        .any(|r| matches!(r, Record::Verify { passed: true, .. })));
    assert_eq!(report.copied, 3);
    assert_eq!(report.links_rewritten, 1);
    Ok(())
}
