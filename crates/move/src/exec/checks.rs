use super::{
    creation_order, find_duplicates, placement, property_placement, source_for, Copyable, ExecError,
};

use std::collections::BTreeMap;

use anyherd_backend::Backend;

use anyherd_core::plan::Plan;

use anyherd_core::{body_link, ObjectId, PropertyValue};

/// Whether a copy of this type reads a markdown body. Files, collections and
/// queries have none, and their markdown read fails on the API.
#[must_use]
pub fn has_markdown_body(type_key: &str) -> bool {
    !matches!(type_key, "file" | "collection" | "query")
}

/// The body of an object in the target, as a copy of `source` would have it, for
/// comparing with the source's body. The API adds the title and the description to
/// the read-back text; `content_of` leaves them out, as the source's own body has.
pub(super) fn read_back_body(read: &str, source: &Copyable) -> String {
    let description = match source.scalars.get("description") {
        Some(PropertyValue::Text(text)) => Some(text.as_str()),
        _ => None,
    };
    body_link::content_of(read, &source.name, description)
}

/// Whether the source object is a collection. An unknown id is not one.
pub(super) fn is_collection(sources: &[Copyable], id: &ObjectId) -> bool {
    sources
        .iter()
        .any(|source| &source.id == id && source.type_key == "collection")
}

/// Refuses a moved collection that holds another moved collection. Uses only the
/// sources and the plan, so it runs before any check that needs a read.
pub(super) fn refuse_nested_collections(
    plan: &Plan,
    sources: &[Copyable],
) -> Result<(), ExecError> {
    for id in &plan.to_move {
        let Some(outer) = sources.iter().find(|source| &source.id == id) else {
            continue;
        };
        for member in &outer.members {
            if plan.to_move.contains(member) && is_collection(sources, member) {
                let inner = source_for(sources, member)?;
                return Err(ExecError::NestedCollection {
                    outer: outer.name.clone(),
                    inner: inner.name.clone(),
                });
            }
        }
    }
    Ok(())
}

/// Every check that can refuse the run. All of them run before the first write.
pub(super) fn preflight(plan: &Plan, sources: &[Copyable]) -> Result<(), ExecError> {
    // First: a nested collection is refused from the sources alone, so it is named
    // even when some other object is still unread.
    refuse_nested_collections(plan, sources)?;
    if !plan.pending.is_empty() {
        return Err(ExecError::Undecided(plan.pending.len()));
    }
    if !plan.needs_fetch.is_empty() {
        return Err(ExecError::NeedsFetch(plan.needs_fetch.clone()));
    }
    for id in &plan.to_move {
        let copy = source_for(sources, id)?;
        for target in &copy.body_links {
            placement(plan, id, target)?;
        }
        for targets in copy.references.values() {
            for target in targets {
                property_placement(plan, id, target)?;
            }
        }
        for member in &copy.members {
            property_placement(plan, id, member)?;
        }
        for mention in &copy.mentions {
            planned(plan, id, &mention.object)?;
        }
    }
    creation_order(plan, sources)?;
    Ok(())
}

/// Refuses the run when a duplicate is not confirmed. Reads only, so nothing is
/// written before the check.
pub(super) async fn refuse_unconfirmed<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    confirmed: &[ObjectId],
    made: &BTreeMap<ObjectId, ObjectId>,
) -> Result<(), ExecError> {
    let names: Vec<String> = find_duplicates(backend, plan, sources, made)
        .await?
        .into_iter()
        .filter(|duplicate| !confirmed.contains(&duplicate.source))
        .map(|duplicate| duplicate.name)
        .collect();
    if names.is_empty() {
        return Ok(());
    }
    Err(ExecError::UnconfirmedDuplicates(names.join(", ")))
}

/// Whether the plan places a mention of `target` from `owner`, before any copy exists.
pub(super) fn planned(plan: &Plan, owner: &ObjectId, target: &ObjectId) -> Result<(), ExecError> {
    let placed = plan.to_move.contains(target)
        || plan.already_in_target.contains(target)
        || plan.references.contains(target)
        || plan.dropped.contains(target);
    if placed {
        Ok(())
    } else {
        Err(ExecError::Unplanned {
            copy: owner.clone(),
            target: target.clone(),
        })
    }
}
