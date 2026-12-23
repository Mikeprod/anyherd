use super::member_target;

use std::collections::BTreeMap;

use anyherd_backend::Backend;

use anyherd_core::plan::Plan;

use anyherd_core::ObjectId;

use crate::exec::{Copyable, ExecError};

/// Checks, after the run's verify, that each copied collection holds the items
/// its source holds, mapped to their copies. A mismatch stops the run.
pub async fn verify<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<(), ExecError> {
    let mut problems = Vec::new();
    for id in &plan.to_move {
        let Some(source) = sources
            .iter()
            .find(|source| source.id == *id && source.type_key == "collection")
        else {
            continue;
        };
        if let Some(problem) = mismatch(backend, plan, source, copies).await? {
            problems.push(problem);
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    Err(ExecError::Verify(problems.join("; ")))
}

/// The items the copy of `source` should hold, in the source's order.
pub(super) fn target_items(
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<Vec<ObjectId>, ExecError> {
    let mut items = Vec::with_capacity(source.members.len());
    for member in &source.members {
        if let Some(target) = member_target(plan, copies, &source.id, member)? {
            items.push(target);
        }
    }
    Ok(items)
}

/// The problem with one copied collection, or `None` when it holds the expected
/// items in order. Reads only.
pub(super) async fn mismatch<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<Option<String>, ExecError> {
    let copy = copies
        .get(&source.id)
        .ok_or_else(|| ExecError::NoCopy(source.id.clone()))?;
    let expected = target_items(plan, source, copies)?;
    let actual = backend.collection_items(&plan.target, copy).await?;
    if actual == expected {
        return Ok(None);
    }
    Ok(Some(format!(
        "collection {copy} does not match {}: it holds {} items, expected {}",
        source.id,
        actual.len(),
        expected.len()
    )))
}
