use super::target_items;

use std::collections::BTreeMap;

use anyherd_backend::Backend;

use anyherd_core::plan::Plan;

use anyherd_core::ObjectId;

use crate::exec::{Copyable, ExecError};

/// Creates the copy of one collection in the target and returns its id. Every
/// item of `source` is either in `copies` (a copy made by this move), kept in the
/// target, or dropped. The copy holds the items in the source's stored order.
pub async fn create_copy<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<ObjectId, ExecError> {
    let items = target_items(plan, source, copies)?;
    Ok(backend
        .create_collection(&plan.target, &source.name, &items)
        .await?)
}

/// Where one item of a collection goes: its copy, its own id when the target has
/// it, or nowhere when the plan drops it. An item the plan does not place is an
/// error, and so is a source object that stays where it is.
pub(super) fn member_target(
    plan: &Plan,
    copies: &BTreeMap<ObjectId, ObjectId>,
    owner: &ObjectId,
    member: &ObjectId,
) -> Result<Option<ObjectId>, ExecError> {
    if let Some(copy) = copies.get(member) {
        return Ok(Some(copy.clone()));
    }
    if plan.to_move.contains(member) {
        return Err(ExecError::NoCopy(member.clone()));
    }
    if plan.already_in_target.contains(member) {
        return Ok(Some(member.clone()));
    }
    if plan.dropped.contains(member) {
        return Ok(None);
    }
    if plan.references.contains(member) {
        return Err(ExecError::KeptLink {
            copy: owner.clone(),
            target: member.clone(),
        });
    }
    Err(ExecError::Unplanned {
        copy: owner.clone(),
        target: member.clone(),
    })
}
