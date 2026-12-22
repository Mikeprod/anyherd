//! Live copies of tasks that link to a template through `source_object` (DESIGN.md
//! section 7, step 5; `docs/OPEN-QUESTIONS.md`, question 12). Ignored by default. Writes only to
//! `ANYHERD_TEST_SPACE` and `ANYHERD_TARGET_SPACE`. Every object carries the marker
//! name. The sweep does not cover templates, so each test deletes its own marked
//! templates from both spaces before it asserts.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyherd_backend::{Backend, HttpBackend};
use anyherd_core::plan::hold_out;
use anyherd_core::{ObjectId, PropertyValue, SpaceId};
use anyherd_move::exec::Copyable;
use anyherd_move::{exec, input, FileLog, Record};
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

/// The target id each reused object maps to, by the source id it came from.
fn reuses_in(path: &Path) -> Result<BTreeMap<String, String>, Failure> {
    Ok(records_in(path)?
        .into_iter()
        .filter_map(|record| match record {
            Record::Reuse { old, new } => Some((old, new)),
            _ => None,
        })
        .collect())
}

async fn create_task(
    backend: &HttpBackend,
    space: &SpaceId,
    name: &str,
) -> Result<ObjectId, Failure> {
    let properties = BTreeMap::from([("done".to_owned(), PropertyValue::Checkbox(false))]);
    Ok(backend
        .create_object(space, "task", name, "Templates probe body", &properties)
        .await?)
}

/// A task template in `space` named with the marker, with the blocks of the space's
/// default task template, so the blocks are real ones the API accepts.
async fn source_template(
    backend: &HttpBackend,
    space: &SpaceId,
    marker: &str,
) -> Result<ObjectId, Failure> {
    let default = backend
        .template_default(space, "task")
        .await?
        .ok_or("the space needs a default task template")?;
    let blocks = backend.read_template(space, &default).await?.blocks;
    Ok(backend
        .create_template(
            space,
            "task",
            &format!("{marker}-template"),
            &BTreeMap::new(),
            &blocks,
        )
        .await?)
}

/// The templates of `space` whose name holds the marker.
async fn marked_templates(
    backend: &HttpBackend,
    space: &SpaceId,
    marker: &str,
) -> Result<Vec<ObjectId>, Failure> {
    Ok(backend
        .objects(space, Some("template"))
        .await?
        .into_iter()
        .filter(|template| template.name.contains(marker))
        .map(|template| template.id)
        .collect())
}

/// Deletes the marked templates of each space, for good.
async fn remove_templates(
    backend: &HttpBackend,
    spaces: &[&SpaceId],
    marker: &str,
) -> Result<(), Failure> {
    for space in spaces {
        for id in marked_templates(backend, space, marker).await? {
            backend.delete_object(space, &id, true).await?;
        }
    }
    Ok(())
}

/// The copy of `task` as the target holds it, when the log names one.
async fn read_copied_task(
    backend: &HttpBackend,
    target: &SpaceId,
    copies: &BTreeMap<String, String>,
    task: &ObjectId,
) -> Result<Option<Copyable>, Failure> {
    let Some(id) = copies.get(task.as_str()) else {
        return Ok(None);
    };
    let keys = input::reference_keys(backend, target).await?;
    Ok(Some(
        input::read_copyable(backend, target, &ObjectId::new(id.clone()), &keys).await?,
    ))
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_task_moves_with_its_template_and_links_to_the_copy() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("templates-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let template = source_template(&backend, &source, &marker).await?;
    let task = create_task(&backend, &source, &format!("{marker}-task")).await?;
    backend
        .set_references(
            &source,
            &task,
            "source_object",
            std::slice::from_ref(&template),
        )
        .await?;

    let roots = vec![task.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;
    assert_eq!(plan.to_move.len(), 2, "the task and its template");

    let path = log_path("templates-copy", stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await;

    let copies = copies_in(&path)?;
    let linked = read_copied_task(&backend, &target, &copies, &task).await;
    let copied_templates = marked_templates(&backend, &target, &marker).await;
    let removed = remove_templates(&backend, &[&source, &target], &marker).await;

    let report = report?;
    removed?;
    println!("template report: {report:?}, log: {}", path.display());
    assert_eq!(report.copied, 2, "the task and the template are copied");
    let copy_template = copies
        .get(template.as_str())
        .ok_or("the log records the template copy")?;
    let linked = linked?.ok_or("the log records the task copy")?;
    assert_eq!(
        linked.references.get("source_object"),
        Some(&vec![ObjectId::new(copy_template.clone())]),
        "the copied task links to the copied template"
    );
    assert_eq!(
        copied_templates?,
        vec![ObjectId::new(copy_template.clone())],
        "the target holds exactly one copy of the template"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_task_reuses_an_identical_template_in_the_target() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("templates-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let template = source_template(&backend, &source, &marker).await?;
    let source_blocks = backend.read_template(&source, &template).await?.blocks;
    // The target already has the same template: same name, type and blocks.
    let existing = backend
        .create_template(
            &target,
            "task",
            &format!("{marker}-template"),
            &BTreeMap::new(),
            &source_blocks,
        )
        .await?;
    let task = create_task(&backend, &source, &format!("{marker}-task")).await?;
    backend
        .set_references(
            &source,
            &task,
            "source_object",
            std::slice::from_ref(&template),
        )
        .await?;

    let roots = vec![task.clone()];
    let (plan, sources) = input::build_plan(&backend, &source, &target, &roots).await?;

    let path = log_path("templates-reuse", stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(&backend, &mut log, &plan, &roots, &sources, &[], stamp).await;

    let reuses = reuses_in(&path)?;
    let copies = copies_in(&path)?;
    let linked = read_copied_task(&backend, &target, &copies, &task).await;
    let templates = marked_templates(&backend, &target, &marker).await;
    let removed = remove_templates(&backend, &[&source, &target], &marker).await;

    report?;
    removed?;
    assert_eq!(
        reuses.get(template.as_str()),
        Some(&existing.to_string()),
        "the log records the target template as reused"
    );
    assert!(
        !copies.contains_key(template.as_str()),
        "no second template is created"
    );
    assert_eq!(
        templates?,
        vec![existing.clone()],
        "the target still holds only the one template"
    );
    let linked = linked?.ok_or("the log records the task copy")?;
    assert_eq!(
        linked.references.get("source_object"),
        Some(&vec![existing]),
        "the copied task links to the reused target template"
    );
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYHERD_TEST_SPACE and ANYHERD_TARGET_SPACE; needs a running Anytype"]
async fn a_held_out_template_is_not_copied_and_the_task_copy_has_no_link() -> TestResult {
    if common::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = stamp()?;
    let marker = format!("templates-live-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let template = source_template(&backend, &source, &marker).await?;
    let task = create_task(&backend, &source, &format!("{marker}-task")).await?;
    backend
        .set_references(
            &source,
            &task,
            "source_object",
            std::slice::from_ref(&template),
        )
        .await?;

    let roots = vec![task.clone()];
    let (plan, _) = input::build_plan(&backend, &source, &target, &roots).await?;
    // The user holds the template out of the move, as the review does.
    let (held_plan, _dropped) = hold_out(&plan, &roots, std::slice::from_ref(&template));
    let held_sources = input::read_sources(&backend, &source, &held_plan).await?;

    let path = log_path("templates-held", stamp);
    let mut log = FileLog::create(&path)?;
    let report = exec::run(
        &backend,
        &mut log,
        &held_plan,
        &roots,
        &held_sources,
        &[],
        stamp,
    )
    .await;

    let copies = copies_in(&path)?;
    let linked = read_copied_task(&backend, &target, &copies, &task).await;
    let templates = marked_templates(&backend, &target, &marker).await;
    let removed = remove_templates(&backend, &[&source, &target], &marker).await;

    report?;
    removed?;
    assert!(
        !copies.contains_key(template.as_str()),
        "the held-out template is not copied"
    );
    assert!(templates?.is_empty(), "the target gets no template");
    let linked = linked?.ok_or("the log records the task copy")?;
    assert!(
        linked
            .references
            .get("source_object")
            .is_none_or(|ids| ids.is_empty()),
        "the copied task has no template link"
    );
    Ok(())
}
