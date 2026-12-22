//! Source deletion (DESIGN.md section 7, step 9). After verify passed, the
//! originals of the moved objects are archived into the source Bin, or deleted for
//! good when the move asks for it. An original that an object outside the move
//! still links to stays, and is reported. Only `run_and_delete` calls this, after
//! `run_confirmed` has returned Ok, which happens only when verify passed.

use super::{source_for, Backend, Copyable, ExecError, Journal, ObjectId, Plan};

use std::collections::{BTreeMap, BTreeSet};

use anyherd_core::props::reference_keys;
use anyherd_core::{ObjectSummary, SpaceId};

use crate::log::Record;

/// The types the object list leaves out, found by a search on each key.
const UNLISTED_TYPES: [&str; 3] = ["file", "collection", "query"];

/// What the move does with the originals once their copies verify.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SourceAction {
    /// Leave the originals where they are (a copy).
    #[default]
    Keep,
    /// Archive the originals into the source Bin, where they can be restored.
    Bin,
    /// Delete the originals for good. Nothing is left to restore.
    Permanent,
}

/// What the delete step did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Deletion {
    /// Originals archived into the source Bin by this run.
    pub deleted: Vec<ObjectId>,
    /// Originals kept, with an object outside the move that still links to each.
    pub kept: Vec<(ObjectId, ObjectId)>,
}

/// Deletes each moved original that has a copy, as `action` says, except the kept
/// ones and those the log already records as deleted. Stops at the first failure,
/// with the deletes before it logged. Each delete is logged before the call that
/// makes it.
pub(super) async fn delete_sources<B, J>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    sources: &[Copyable],
    records: &[Record],
    copies: &BTreeMap<ObjectId, ObjectId>,
    action: SourceAction,
) -> Result<Deletion, ExecError>
where
    B: Backend,
    J: Journal,
{
    let done: BTreeSet<String> = records
        .iter()
        .filter_map(|record| match record {
            Record::Delete { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect();
    let moved: BTreeSet<ObjectId> = plan.to_move.iter().cloned().collect();
    let referrers = kept_referrers(backend, plan, &moved).await?;
    let pending: Vec<ObjectId> = deletion_order(plan, sources)?
        .into_iter()
        .filter(|original| !done.contains(&original.to_string()))
        .collect();
    // Checked before the first archive, so a missing copy archives nothing.
    if let Some(original) = pending
        .iter()
        .find(|original| !copies.contains_key(*original))
    {
        return Err(ExecError::NoCopy(original.clone()));
    }
    let mut deletion = Deletion::default();
    for original in pending {
        if let Some(referrer) = referrers.get(&original) {
            deletion.kept.push((original, referrer.clone()));
            continue;
        }
        // The call comes first: a failed call must not leave a record that says the
        // original is gone. An original already in the Bin was archived by a run
        // that stopped before its record was written, so only the record is missing
        // for a Bin delete. A permanent delete also takes an object from the Bin.
        let permanent = action == SourceAction::Permanent;
        if permanent || !backend.object_archived(&plan.source, &original).await? {
            backend
                .delete_object(&plan.source, &original, permanent)
                .await?;
        }
        journal.append(&Record::Delete {
            id: original.to_string(),
            permanent,
        })?;
        deletion.deleted.push(original);
    }
    Ok(deletion)
}

/// The moved originals in the order they are deleted: collections and queries
/// first, since they refer to other objects, then the rest in plan order.
pub(super) fn deletion_order(
    plan: &Plan,
    sources: &[Copyable],
) -> Result<Vec<ObjectId>, ExecError> {
    let mut order = Vec::new();
    for (position, id) in plan.to_move.iter().enumerate() {
        let source = source_for(sources, id)?;
        order.push((referrer_rank(&source.type_key), position, id.clone()));
    }
    order.sort();
    Ok(order.into_iter().map(|(_, _, id)| id).collect())
}

fn referrer_rank(type_key: &str) -> u8 {
    match type_key {
        "collection" | "query" => 0,
        _ => 1,
    }
}

/// For each moved original that an object outside the move still links to, the
/// first such object. Reads every object of the source space, its links included.
/// A moved object that links to another moved object does not keep it.
async fn kept_referrers<B: Backend>(
    backend: &B,
    plan: &Plan,
    moved: &BTreeSet<ObjectId>,
) -> Result<BTreeMap<ObjectId, ObjectId>, ExecError> {
    let keys = reference_keys(&backend.properties(&plan.source).await?);
    let mut referrers = BTreeMap::new();
    for summary in source_objects(backend, &plan.source).await? {
        if moved.contains(&summary.id) {
            continue;
        }
        let node = backend
            .object_node(&plan.source, &summary.id, &keys)
            .await?;
        let mut targets = node.refs;
        // A collection's members are links too, and the object list does not show them.
        if summary.type_key == "collection" {
            targets.extend(backend.collection_items(&plan.source, &summary.id).await?);
        }
        for target in targets {
            if moved.contains(&target) {
                referrers
                    .entry(target)
                    .or_insert_with(|| summary.id.clone());
            }
        }
    }
    Ok(referrers)
}

/// Every object of the source space: the object list, each type the list leaves
/// out, and the Bin, since an archived object can still link to a moved original
/// (`docs/OPEN-QUESTIONS.md`, question 3). An object found twice is listed once.
async fn source_objects<B: Backend>(
    backend: &B,
    space: &SpaceId,
) -> Result<Vec<ObjectSummary>, ExecError> {
    let mut found: BTreeMap<ObjectId, ObjectSummary> = BTreeMap::new();
    for summary in backend.objects(space, None).await? {
        found.entry(summary.id.clone()).or_insert(summary);
    }
    for summary in backend.archived_objects(space).await? {
        found.entry(summary.id.clone()).or_insert(summary);
    }
    for key in UNLISTED_TYPES {
        for summary in backend.objects(space, Some(key)).await? {
            found.entry(summary.id.clone()).or_insert(summary);
        }
    }
    Ok(found.into_values().collect())
}
