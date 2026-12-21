use super::{
    body_token, file_links_placed, placement, refer_kept, source_for, Copyable, ExecError,
    Placement,
};

use std::collections::{BTreeMap, BTreeSet};

use anyterm_core::body_link;

use anyterm_core::plan::Plan;

use anyterm_core::ObjectId;

/// The body of `source` as the copy will be written, with a placeholder where each
/// body link to a moved or kept object goes. Mentions are not placed: they need the
/// copies, and a body with mentions is never matched exactly.
pub(super) fn expected_body(
    plan: &Plan,
    source: &Copyable,
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<String, ExecError> {
    let mut links = Vec::with_capacity(source.body_links.len());
    for (index, target) in source.body_links.iter().enumerate() {
        let token = match placement(plan, &source.id, target)? {
            Placement::Dropped | Placement::Referenced => None,
            Placement::Moved | Placement::Kept => Some(body_token(index)),
        };
        links.push((target.clone(), token));
    }
    let markdown = file_links_placed(plan, source, copies, &source.markdown);
    Ok(body_link::place(
        &refer_kept(plan, source, &markdown),
        &links,
    ))
}

/// The moved objects, each after the moved objects its mentions point at, so a
/// mention is written with its target's copy id. A cycle, which includes a
/// mention of itself, has no such order and is refused.
pub(super) fn creation_order(
    plan: &Plan,
    sources: &[Copyable],
) -> Result<Vec<ObjectId>, ExecError> {
    let mut order = Vec::new();
    let mut done = BTreeSet::new();
    let mut active = BTreeSet::new();
    for id in &plan.to_move {
        visit(id, plan, sources, &mut active, &mut done, &mut order)?;
    }
    Ok(order)
}

pub(super) fn visit(
    id: &ObjectId,
    plan: &Plan,
    sources: &[Copyable],
    active: &mut BTreeSet<ObjectId>,
    done: &mut BTreeSet<ObjectId>,
    order: &mut Vec<ObjectId>,
) -> Result<(), ExecError> {
    if done.contains(id) {
        return Ok(());
    }
    if !active.insert(id.clone()) {
        return Err(ExecError::MentionCycle(id.clone()));
    }
    let source = source_for(sources, id)?;
    for mention in &source.mentions {
        if plan.to_move.contains(&mention.object) {
            visit(&mention.object, plan, sources, active, done, order)?;
        }
    }
    for file in anyterm_backend::file_block_targets(&source.blocks) {
        if plan.to_move.contains(&file) {
            visit(&file, plan, sources, active, done, order)?;
        }
    }
    active.remove(id);
    done.insert(id.clone());
    order.push(id.clone());
    Ok(())
}
