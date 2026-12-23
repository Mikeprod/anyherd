use super::{
    copy_of, expected_body, has_markdown_body, mention_target, placed_id, placement,
    property_placement, read_back_body, source_for, Copyable, ExecError, Journal, Placement,
};

use std::collections::{BTreeMap, BTreeSet};

use anyherd_backend::Backend;

use anyherd_core::body_link;

use anyherd_core::plan::Plan;

use anyherd_core::ObjectId;

use super::links::has_property_links;

use crate::log::Record;

/// Step 8: reads each copy back and checks its type, name, links, values and body
/// against the plan. A mismatch is logged and stops the run, so the source is never
/// archived.
pub(super) async fn verify<B: Backend, J: Journal>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    sources: &[Copyable],
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<(), ExecError> {
    let mut problems = Vec::new();
    for id in &plan.to_move {
        let source = source_for(sources, id)?;
        let copy = copy_of(copies, id)?;
        let keys: BTreeSet<String> = if has_property_links(source) {
            source.references.keys().cloned().collect()
        } else {
            BTreeSet::new()
        };
        let node = backend.object_node(&plan.target, copy, &keys).await?;
        let got: BTreeSet<ObjectId> = node.refs.iter().cloned().collect();
        let expected = expected_refs(plan, source, copies)?;
        if node.space != plan.target
            || node.type_key != source.type_key
            || node.name != source.name
            || got != expected
        {
            problems.push(format!("{copy} does not match {id}"));
        }
        for problem in content_problems(backend, plan, source, copies, copy).await? {
            problems.push(format!("{copy} does not match {id}: {problem}"));
        }
    }
    if problems.is_empty() {
        journal.append(&Record::Verify {
            passed: true,
            detail: format!("{} copies", plan.to_move.len()),
        })?;
        return Ok(());
    }
    let detail = problems.join("; ");
    journal.append(&Record::Verify {
        passed: false,
        detail: detail.clone(),
    })?;
    Err(ExecError::Verify(detail))
}

/// What is wrong with the copy's values and body, read back. The values must equal
/// the source's. The body is compared as the reuse rule compares it
/// (`body_link::comparable`). A body with mentions is not compared, since it reads
/// back flattened to names. Files, collections and queries have no body to read.
async fn content_problems<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
    copy: &ObjectId,
) -> Result<Vec<String>, ExecError> {
    let mut problems = Vec::new();
    let stored = backend.object_properties(&plan.target, copy).await?;
    for (key, value) in &source.scalars {
        if stored.get(key) != Some(value) {
            problems.push(format!("property {key} is not {value}"));
        }
    }
    if has_markdown_body(&source.type_key) && source.mentions.is_empty() {
        let read = backend.object_markdown(&plan.target, copy).await?;
        let body = read_back_body(&read, source);
        let expected = expected_body(plan, source, copies)?;
        if body_link::comparable(&body) != body_link::comparable(&expected) {
            problems.push("body differs".to_owned());
        }
    }
    Ok(problems)
}

/// The references a copy should hold after the rewrite, in target ids.
pub(super) fn expected_refs(
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<BTreeSet<ObjectId>, ExecError> {
    let mut expected = BTreeSet::new();
    let property_links = if has_property_links(source) {
        source.references.clone()
    } else {
        BTreeMap::new()
    };
    for targets in property_links.values() {
        for old in targets {
            match property_placement(plan, &source.id, old)? {
                Placement::Moved => {
                    expected.insert(copy_of(copies, old)?.clone());
                }
                Placement::Kept => {
                    expected.insert(old.clone());
                }
                Placement::Dropped | Placement::Referenced => {}
            }
        }
    }
    for old in &source.body_links {
        if let Some(target) = placed_id(plan, copies, &source.id, old)? {
            expected.insert(target);
        }
    }
    for old in anyherd_backend::file_block_targets(&source.blocks) {
        match placement(plan, &source.id, &old)? {
            Placement::Moved => {
                expected.insert(copy_of(copies, &old)?.clone());
            }
            Placement::Kept => {
                expected.insert(old.clone());
            }
            Placement::Dropped | Placement::Referenced => {}
        }
    }
    for mention in &source.mentions {
        // A Reference is written as text, so the copy stores no mention for it.
        if plan.references.contains(&mention.object) {
            continue;
        }
        if let Some(target) = mention_target(plan, copies, &source.id, &mention.object)? {
            expected.insert(target);
        }
    }
    Ok(expected)
}
