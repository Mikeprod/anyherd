//! Live review decisions on a move's dependencies: Drop, Reference and Move, each
//! set on the plan the way the review sets it (DESIGN.md section 7, step 3).
//! Ignored by default. Writes only to `ANYHERD_TEST_SPACE` (the probes) and
//! `ANYHERD_TARGET_SPACE` (the copies). Each test names its objects with its own
//! marker (`decide-live-drop-...`, `decide-live-reference-...`,
//! `decide-live-move-...`), so one test's cleanup never matches another's objects.
//! Sources stay in place: deleting the source is milestone M6.
//!
//! Only task objects are created, and none is linked to a template. Templates through
//! `source_object` are in `live_templates.rs`, and the verify check is in `live_verify.rs`.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_backend::{Backend, HttpBackend};
use anyherd_core::{mention, ObjectId, PropertyValue, SpaceId};
use anyherd_move::{exec, input, FileLog, Record};

use common::{live_backend, Sweep, TestResult};

type Failure = Box<dyn std::error::Error>;

/// The objects-format property a task links to another task through.
const LINK_KEY: &str = "linked_projects";

fn now_secs() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

/// A task with a body, created as `live_move.rs` creates its probes.
async fn create_task(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
    body: &str,
) -> Result<ObjectId, Failure> {
    let properties = BTreeMap::from([
        ("done".to_owned(), PropertyValue::Checkbox(false)),
        (
            "description".to_owned(),
            PropertyValue::Text(format!("review decision probe {name}")),
        ),
    ]);
    Ok(backend
        .create_object(space, "task", name, body, &properties)
        .await?)
}

/// The references a copy holds in the target, through the link property.
async fn copy_refs(
    backend: &HttpBackend,
    target: &SpaceId,
    copy: &ObjectId,
) -> Result<BTreeSet<ObjectId>, Failure> {
    let keys = BTreeSet::from([LINK_KEY.to_owned()]);
    Ok(backend
        .object_node(target, copy, &keys)
        .await?
        .refs
        .into_iter()
        .collect())
}

/// The copy the log names for `old`.
fn copy_of(records: &[Record], old: &ObjectId) -> Result<ObjectId, Failure> {
    records
        .iter()
        .find_map(|record| match record {
            Record::Copy { old: from, new } if from == old.as_str() => {
                Some(ObjectId::new(new.clone()))
            }
            _ => None,
        })
        .ok_or_else(|| format!("the log names no copy of {old}").into())
}

/// Whether the log names `old` in a `copy` record, so a copy of it was made.
fn copied(records: &[Record], old: &ObjectId) -> bool {
    records
        .iter()
        .any(|record| matches!(record, Record::Copy { old: from, .. } if from == old.as_str()))
}

fn records_in(path: &std::path::Path) -> Result<Vec<Record>, Failure> {
    Ok(anyherd_move::parse(&std::fs::read_to_string(path)?)?)
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs ANYHERD_API_KEY and a running Anytype"]
async fn a_dependency_decided_drop_is_removed_from_the_copy_and_stays_in_the_source() -> TestResult
{
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now_secs()?;
    let _sweep = Sweep::from_env(&[&source, &target], format!("decide-live-drop-{stamp}"))?;

    let name_a = format!("decide-live-drop-{stamp}-a");
    let name_b = format!("decide-live-drop-{stamp}-b");
    let a = create_task(&backend, &source, &name_a, "Probe body").await?;
    let b = create_task(&backend, &source, &name_b, "Probe body").await?;
    backend
        .set_references(&source, &a, LINK_KEY, std::slice::from_ref(&b))
        .await?;

    // The plan as the TUI builds it, with a as the root. b is a dependency.
    let roots = vec![a.clone()];
    let (mut plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert!(plan.to_move.contains(&b), "b is a dependency of a");

    // The review's decision on b: Drop. b leaves the move, and the copy of a
    // loses its link to b.
    plan.to_move.retain(|id| id != &b);
    plan.dropped = vec![b.clone()];

    let path = std::env::temp_dir()
        .join(format!("anyherd-live-decide-drop-{stamp}"))
        .join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("move log: {}", path.display());

    let records = records_in(&path)?;
    let copy_of_a = copy_of(&records, &a)?;
    assert_eq!(report.copied, 1, "only a is copied; b is dropped");
    assert!(
        !copy_refs(&backend, &target, &copy_of_a).await?.contains(&b),
        "the copy of a must no longer reference b"
    );
    assert!(
        records.iter().any(|r| matches!(
            r,
            Record::Drop { target_old, .. } if target_old == b.as_str()
        )),
        "the log has a Drop record naming b"
    );
    let original = backend.object_node(&source, &b, &BTreeSet::new()).await?;
    assert!(
        original.space == source && original.name == name_b,
        "b must stay in the source under its own name"
    );
    Ok(())
}

/// The kept mention is plain text in the copy: no object is named as a mention, and the
/// text of the mention stays.
async fn check_reference_copy(
    backend: &HttpBackend,
    target: &SpaceId,
    copy_of_root: &ObjectId,
) -> TestResult {
    let mentions = backend.object_mentions(target, copy_of_root).await?;
    assert!(
        mentions.is_empty(),
        "a Reference is written as text: the copy names no object as a mention"
    );
    let body = backend.object_markdown(target, copy_of_root).await?;
    assert!(
        body.contains("Mentions Kept one."),
        "the copy keeps the mention's text, got: {body}"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs ANYHERD_API_KEY and a running Anytype"]
async fn a_mention_decided_reference_is_kept_as_text_in_the_copy() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now_secs()?;
    let _sweep = Sweep::from_env(
        &[&source, &target],
        format!("decide-live-reference-{stamp}"),
    )?;

    let kept = create_task(
        &backend,
        &source,
        &format!("decide-live-reference-{stamp}-kept"),
        "Probe body",
    )
    .await?;
    let markdown = format!("Mentions {}.", mention::markup(&kept, "Kept one"));
    let root = create_task(
        &backend,
        &source,
        &format!("decide-live-reference-{stamp}-root"),
        &markdown,
    )
    .await?;

    // The plan as the TUI builds it. kept is reached through the mention only.
    let roots = vec![root.clone()];
    let (mut plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert!(plan.to_move.contains(&kept), "the mention is a dependency");

    // The review's decision on kept: Reference. It stays in the source.
    plan.to_move.retain(|id| id != &kept);
    plan.references = vec![kept.clone()];

    let path = std::env::temp_dir()
        .join(format!("anyherd-live-decide-reference-{stamp}"))
        .join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("move log: {}", path.display());

    let records = records_in(&path)?;
    let copy_of_root = copy_of(&records, &root)?;
    assert_eq!(report.copied, 1, "only the root is copied");
    assert!(
        !copied(&records, &kept),
        "no copy record may name the kept object"
    );
    assert!(
        records.iter().any(|r| matches!(
            r,
            Record::KeptLink { target_old, .. } if target_old == kept.as_str()
        )),
        "the log has a KeptLink record naming the kept object"
    );
    check_reference_copy(&backend, &target, &copy_of_root).await
}

/// Moves a root whose mention to `kept` is decided Reference, and returns `kept` and
/// the copy of the root. `kept` stays in the source.
async fn move_with_reference_mention(
    backend: &HttpBackend,
    source: &SpaceId,
    target: &SpaceId,
    stamp: u64,
) -> Result<(ObjectId, ObjectId), Failure> {
    let kept = create_task(
        backend,
        source,
        &format!("decide-live-reference-{stamp}-kept"),
        "Probe body",
    )
    .await?;
    let markdown = format!("Mentions {}.", mention::markup(&kept, "Kept one"));
    let root = create_task(
        backend,
        source,
        &format!("decide-live-reference-{stamp}-root"),
        &markdown,
    )
    .await?;
    let roots = vec![root.clone()];
    let (mut plan, sources) = input::build_plan(backend, source, target, &roots).await?;
    plan.to_move.retain(|id| id != &kept);
    plan.references = vec![kept.clone()];

    let path = std::env::temp_dir()
        .join(format!("anyherd-live-reference-edit-{stamp}"))
        .join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    exec::run(backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    let records = records_in(&path)?;
    Ok((kept, copy_of(&records, &root)?))
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs ANYHERD_API_KEY and a running Anytype"]
async fn a_copy_with_a_reference_mention_accepts_a_later_edit() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    // Regression: a `<mention>` in the copy to an object of the source is unresolved in
    // the target, and every later PATCH of the copy was refused with 422.
    let (source, target, backend) = live_backend()?;
    let stamp = now_secs()?;
    let _sweep = Sweep::from_env(
        &[&source, &target],
        format!("decide-live-reference-{stamp}"),
    )?;
    let (_kept, copy) = move_with_reference_mention(&backend, &source, &target, stamp).await?;

    let probe = create_task(
        &backend,
        &target,
        &format!("decide-live-reference-{stamp}-edit"),
        "Probe body",
    )
    .await?;
    backend
        .set_references(&target, &copy, LINK_KEY, std::slice::from_ref(&probe))
        .await
        .map_err(|error| format!("a later edit of the copy is accepted: {error}"))?;
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs ANYHERD_API_KEY and a running Anytype"]
async fn a_dependency_decided_move_is_copied_and_the_link_points_at_its_copy() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now_secs()?;
    let _sweep = Sweep::from_env(&[&source, &target], format!("decide-live-move-{stamp}"))?;

    let a = create_task(
        &backend,
        &source,
        &format!("decide-live-move-{stamp}-a"),
        "Probe body",
    )
    .await?;
    let b = create_task(
        &backend,
        &source,
        &format!("decide-live-move-{stamp}-b"),
        "Probe body",
    )
    .await?;
    backend
        .set_references(&source, &a, LINK_KEY, std::slice::from_ref(&b))
        .await?;

    // The plan as the TUI builds it. b stays in to_move: the review's decision is Move.
    let roots = vec![a.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert!(plan.to_move.contains(&b), "b is a dependency of a");

    let path = std::env::temp_dir()
        .join(format!("anyherd-live-decide-move-{stamp}"))
        .join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("move log: {}", path.display());

    let records = records_in(&path)?;
    let copy_of_a = copy_of(&records, &a)?;
    let copy_of_b = copy_of(&records, &b)?;
    assert!(
        records.iter().any(|r| matches!(
            r,
            Record::Copy { old, .. } if old == b.as_str()
        )),
        "the log has a Copy record naming b"
    );
    assert!(
        records.iter().any(|r| matches!(
            r,
            Record::LinkRewrite { target_old, target_new, .. }
                if target_old == b.as_str() && target_new == copy_of_b.as_str()
        )),
        "the link from a's copy is rewritten to b's copy"
    );
    assert!(
        copy_refs(&backend, &target, &copy_of_a)
            .await?
            .contains(&copy_of_b),
        "the copy of a references the copy of b"
    );
    assert_eq!(report.copied, 2, "a and b are both copied");
    Ok(())
}
