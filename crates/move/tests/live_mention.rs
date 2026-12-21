//! Live move of a task whose body mentions two objects: one that moves, which
//! must point at its copy, and one that stays in the source, which becomes plain
//! text in the copy (a Reference, logged as `KeptLink`). Ignored by default. Writes only to
//! `ANYTERM_TEST_SPACE` (probes) and `ANYTERM_TARGET_SPACE` (copies). Probes and
//! objects are named `mention-live-<stamp>-...` (the first test) and
//! `mention-far-<stamp>-...` (the second). The prefixes differ so that one test's
//! cleanup never matches the other's objects.

mod common;

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::{Backend, HttpBackend};
use anyterm_core::mention;
use anyterm_core::{ObjectId, PropertyValue, SpaceId};
use anyterm_move::{exec, input, FileLog, Record};

use common::{live_backend, Sweep, TestResult};

type Failure = Box<dyn std::error::Error>;

fn now() -> Result<u64, Failure> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

async fn create_plain(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
) -> Result<ObjectId, Failure> {
    let properties = BTreeMap::from([("done".to_owned(), PropertyValue::Checkbox(false))]);
    Ok(backend
        .create_object(space, "task", name, "Probe body", &properties)
        .await?)
}

/// The copy of `original`, as the log records it.
fn copy_of(records: &[Record], original: &ObjectId) -> Result<ObjectId, Failure> {
    records
        .iter()
        .find_map(|record| match record {
            Record::Copy { old, new } if old == original.as_str() => {
                Some(ObjectId::new(new.clone()))
            }
            _ => None,
        })
        .ok_or_else(|| format!("the log names no copy of {original}").into())
}

/// The ids the copy's mentions point at.
async fn mention_targets(
    backend: &HttpBackend,
    target: &SpaceId,
    copy: &ObjectId,
) -> Result<Vec<ObjectId>, Failure> {
    let mentions = backend.object_mentions(target, copy).await?;
    Ok(mentions.iter().map(|m| m.object.clone()).collect())
}

/// The moved mention points at its copy; the kept one is plain text, not a link.
async fn check_copied_body(
    backend: &HttpBackend,
    target: &SpaceId,
    copy_of_root: &ObjectId,
    copy_of_moved: &ObjectId,
    moved: &ObjectId,
    kept: &ObjectId,
) -> TestResult {
    let targets = mention_targets(backend, target, copy_of_root).await?;
    let copied_body = backend.object_markdown(target, copy_of_root).await?;
    assert!(
        !copied_body.contains(moved.as_str()),
        "the copy links to the moved object's copy, not the source: {copied_body}"
    );
    assert_eq!(
        targets,
        vec![copy_of_moved.clone()],
        "only the moved mention points at a copy"
    );
    assert!(
        copied_body.contains("Kept one") && !copied_body.contains(kept.as_str()),
        "the kept mention is plain text in the copy (DESIGN section 7): {copied_body}"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_mention_follows_a_moved_object_and_keeps_a_kept_one() -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now()?;
    let _sweep = Sweep::from_env(&[&source, &target], format!("mention-live-{stamp}"))?;

    let moved = create_plain(&backend, &source, &format!("mention-live-{stamp}-moved")).await?;
    let kept = create_plain(&backend, &source, &format!("mention-live-{stamp}-kept")).await?;
    let markdown = format!(
        "Mentions {} and {}.",
        mention::markup(&moved, "Moved one"),
        mention::markup(&kept, "Kept one")
    );
    let root = backend
        .create_object(
            &source,
            "task",
            &format!("mention-live-{stamp}-root"),
            &markdown,
            &BTreeMap::new(),
        )
        .await?;
    println!("source: root={root} moved={moved} kept={kept}");

    // The plan as the TUI builds it, then the review's decision on `kept`: it stays
    // in the source, as a Reference.
    let (mut plan, sources) =
        input::build_plan(&backend, &source, &target, std::slice::from_ref(&root)).await?;
    assert!(plan.to_move.contains(&kept), "the mention is a dependency");
    plan.to_move.retain(|id| id != &kept);
    plan.references = vec![kept.clone()];
    let roots = vec![root.clone()];

    let stamp_dir = std::env::temp_dir().join(format!("anyterm-live-mention-{stamp}"));
    let path = stamp_dir.join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    println!("move log: {}", path.display());

    let records = anyterm_move::parse(&std::fs::read_to_string(&path)?)?;
    let copy_of_root = copy_of(&records, &root)?;
    let copy_of_moved = copy_of(&records, &moved)?;
    println!("copies: root={copy_of_root} moved={copy_of_moved}");

    assert_eq!(report.copied, 2, "the root and the moved mention");
    check_copied_body(
        &backend,
        &target,
        &copy_of_root,
        &copy_of_moved,
        &moved,
        &kept,
    )
    .await?;
    assert!(records.iter().any(|r| matches!(
        r,
        Record::KeptLink { target_old, .. } if target_old == kept.as_str()
    )));
    assert!(records
        .iter()
        .any(|r| matches!(r, Record::Verify { passed: true, .. })));
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn a_mention_to_an_object_already_in_the_target_is_kept_in_place_and_not_copied() -> TestResult
{
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = now()?;
    let _sweep = Sweep::from_env(&[&source, &target], format!("mention-far-{stamp}"))?;

    // The far object lives in the target space; the root in the source mentions it.
    let far = create_plain(&backend, &target, &format!("mention-far-{stamp}-far")).await?;
    let markdown = format!("Points at {}.", mention::markup(&far, "Far one"));
    let root = backend
        .create_object(
            &source,
            "task",
            &format!("mention-far-{stamp}-near"),
            &markdown,
            &BTreeMap::new(),
        )
        .await?;

    let (plan, sources) =
        input::build_plan(&backend, &source, &target, std::slice::from_ref(&root)).await?;
    assert!(!plan.to_move.contains(&far), "the far object is not moved");
    // The far object is read from the target, where it is already in place, so it is
    // not a Reference (`read_in_target` in `input/plan.rs`).
    assert!(
        plan.references.is_empty(),
        "the object in the target is already in place: {:?}",
        plan.references
    );

    let stamp_dir = std::env::temp_dir().join(format!("anyterm-live-far-{stamp}"));
    let path = stamp_dir.join("move.jsonl");
    let mut log = FileLog::create(&path)?;
    let roots = vec![root.clone()];
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await?;
    assert_eq!(report.copied, 1, "only the root is copied");

    let records = anyterm_move::parse(&std::fs::read_to_string(&path)?)?;
    let copy_of_root = copy_of(&records, &root)?;
    let targets = mention_targets(&backend, &target, &copy_of_root).await?;
    assert_eq!(
        targets,
        vec![far.clone()],
        "the copy keeps its mention to the object in place"
    );
    assert!(
        !records.iter().any(|r| matches!(
            r,
            Record::KeptLink { target_old, .. } if target_old == far.as_str()
        )),
        "no Reference is logged for an object already in the target"
    );
    Ok(())
}
