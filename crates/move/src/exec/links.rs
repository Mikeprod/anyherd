use super::{body_token, copy_of, source_for, Copyable, ExecError, Journal, Placement};

use std::collections::BTreeMap;

use anyterm_backend::Backend;

use anyterm_core::body_link;

use anyterm_core::plan::Plan;

use anyterm_core::ObjectId;

use crate::log::Record;

/// Whether a copy's reference properties are written and verified. A file's are
/// system-managed (its inverse links follow the page's file block), and the API refuses
/// a write to a file object, so a file has none of its own.
pub(super) fn has_property_links(source: &Copyable) -> bool {
    source.type_key != "file"
}

/// Writes every non-empty reference property of each copy, with the ids of the
/// copies in place of the moved originals. Returns (rewritten, dropped) counts.
pub(super) async fn rewrite_links<B: Backend, J: Journal>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    sources: &[Copyable],
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<(usize, usize), ExecError> {
    let (mut rewritten, mut dropped) = (0, 0);
    for id in &plan.to_move {
        let source = source_for(sources, id)?;
        let copy = copy_of(copies, id)?;
        let references = if has_property_links(source) {
            source.references.clone()
        } else {
            BTreeMap::new()
        };
        for (key, targets) in &references {
            if targets.is_empty() {
                continue;
            }
            let mut new_targets = Vec::new();
            for old in targets {
                match property_placement(plan, id, old)? {
                    Placement::Moved => {
                        let target_new = copy_of(copies, old)?;
                        journal.append(&Record::LinkRewrite {
                            object_old: id.to_string(),
                            object_new: copy.to_string(),
                            target_old: old.to_string(),
                            target_new: target_new.to_string(),
                        })?;
                        new_targets.push(target_new.clone());
                        rewritten += 1;
                    }
                    Placement::Kept => new_targets.push(old.clone()),
                    Placement::Referenced => {
                        return Err(ExecError::KeptLink {
                            copy: id.clone(),
                            target: old.clone(),
                        })
                    }
                    Placement::Dropped => {
                        journal.append(&Record::Drop {
                            object_old: id.to_string(),
                            object_new: copy.to_string(),
                            target_old: old.to_string(),
                        })?;
                        dropped += 1;
                    }
                }
            }
            backend
                .set_references(&plan.target, copy, key, &new_targets)
                .await?;
        }
        let (links, link_drops) = write_body_links(backend, journal, plan, source, copies).await?;
        rewritten += links;
        dropped += link_drops;
    }
    Ok((rewritten, dropped))
}

/// Writes each body link of a copy as a link block, as a mention is written. A link
/// kept as a Reference is already in the copy's text as a markdown link, so it gets no
/// block; it is logged as kept. Returns (rewritten, dropped) counts.
pub(super) async fn write_body_links<B: Backend, J: Journal>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<(usize, usize), ExecError> {
    let copy = copy_of(copies, &source.id)?;
    let styles = backend
        .object_body_link_styles(&plan.source, &source.id)
        .await?;
    let (mut rewritten, mut dropped) = (0, 0);
    for (index, old) in source.body_links.iter().enumerate() {
        if placement(plan, &source.id, old)? == Placement::Referenced {
            journal.append(&Record::KeptLink {
                object: copy.to_string(),
                target_old: old.to_string(),
            })?;
            continue;
        }
        let Some(target) = placed_id(plan, copies, &source.id, old)? else {
            journal.append(&Record::Drop {
                object_old: source.id.to_string(),
                object_new: copy.to_string(),
                target_old: old.to_string(),
            })?;
            dropped += 1;
            continue;
        };
        if placement(plan, &source.id, old)? == Placement::Moved {
            journal.append(&Record::LinkRewrite {
                object_old: source.id.to_string(),
                object_new: copy.to_string(),
                target_old: old.to_string(),
                target_new: target.to_string(),
            })?;
            rewritten += 1;
        }
        let style = styles.get(old).cloned().unwrap_or_default();
        backend
            .place_body_link(&plan.target, copy, &body_token(index), &target, &style)
            .await?;
    }
    Ok((rewritten, dropped))
}

/// `body` with each body link kept as a Reference written as a markdown link to its
/// object in the source, so the copy keeps pointing at the original.
pub(super) fn refer_kept(plan: &Plan, source: &Copyable, body: &str) -> String {
    let kept: Vec<ObjectId> = source
        .body_links
        .iter()
        .filter(|target| plan.references.contains(target))
        .cloned()
        .collect();
    body_link::refer(body, &kept, plan.source.as_str())
}

/// The id a link of `owner` takes in the target as a link block: the copy of a moved
/// object, the same id for an object already there. None when the link is dropped or
/// kept as a Reference (a text link, which has no block).
pub(super) fn placed_id(
    plan: &Plan,
    copies: &BTreeMap<ObjectId, ObjectId>,
    owner: &ObjectId,
    old: &ObjectId,
) -> Result<Option<ObjectId>, ExecError> {
    Ok(match placement(plan, owner, old)? {
        Placement::Moved => Some(copy_of(copies, old)?.clone()),
        Placement::Kept => Some(old.clone()),
        Placement::Dropped | Placement::Referenced => None,
    })
}

/// The placement of a property link. A property cannot keep a reference, so a target
/// the plan keeps as a Reference is refused here.
pub(super) fn property_placement(
    plan: &Plan,
    copy: &ObjectId,
    target: &ObjectId,
) -> Result<Placement, ExecError> {
    match placement(plan, copy, target)? {
        Placement::Referenced => Err(ExecError::KeptLink {
            copy: copy.clone(),
            target: target.clone(),
        }),
        other => Ok(other),
    }
}

/// Decides what happens to one link of a moved object. A link the plan does not
/// place is an error. A target the plan keeps as a Reference is `Referenced`: only a
/// body link or a mention may take that.
pub(super) fn placement(
    plan: &Plan,
    copy: &ObjectId,
    target: &ObjectId,
) -> Result<Placement, ExecError> {
    if plan.to_move.contains(target) {
        Ok(Placement::Moved)
    } else if plan.already_in_target.contains(target) {
        Ok(Placement::Kept)
    } else if plan.dropped.contains(target) {
        Ok(Placement::Dropped)
    } else if plan.references.contains(target) {
        Ok(Placement::Referenced)
    } else {
        Err(ExecError::Unplanned {
            copy: copy.clone(),
            target: target.clone(),
        })
    }
}
