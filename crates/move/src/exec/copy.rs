use super::{
    copy_blocks, copy_markdown, creation_order, existing_copy, log_mentions, now_secs,
    same_file_in_target, source_for, Copyable, ExecError, Journal,
};

use std::collections::BTreeMap;

use anyterm_backend::Backend;

use anyterm_core::plan::Plan;

use anyterm_core::ObjectId;

use crate::log::Record;

use crate::{collection_copy, file_copy, query_copy};

/// Creates a copy of each moved object that has none yet, in plan order. The
/// intent is logged before the create and the copy after it (DESIGN.md section 7).
/// `progress` is called after each object that gets a copy, created or reused.
pub(super) async fn copy_missing<B, J, P>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    sources: &[Copyable],
    copies: &mut BTreeMap<ObjectId, ObjectId>,
    confirmed: &[ObjectId],
    progress: &mut P,
) -> Result<(usize, usize), ExecError>
where
    B: Backend,
    J: Journal,
    P: FnMut(usize, usize),
{
    let (mut made, mut reused) = (0, 0);
    let total = plan.to_move.len();
    let mut done = plan
        .to_move
        .iter()
        .filter(|id| copies.contains_key(*id))
        .count();
    for id in creation_order(plan, sources)? {
        if copies.contains_key(&id) {
            continue;
        }
        let source = source_for(sources, &id)?;
        if source.type_key == "collection" {
            // A collection is copied after its members, in `copy_collections`.
            continue;
        }
        // Templates are copied before the objects, in `copy_templates`.
        if source.type_key == "template" {
            continue;
        }
        let markdown = copy_markdown(plan, source, copies)?;
        // A confirmed duplicate is copied even when the target holds an equal object.
        let existing = if confirmed.contains(&id) {
            None
        } else {
            existing_copy_for(backend, plan, source, &markdown).await?
        };
        if let Some(existing) = existing {
            journal.append(&Record::Reuse {
                old: id.to_string(),
                new: existing.to_string(),
            })?;
            log_mentions(journal, plan, source, &existing)?;
            copies.insert(id.clone(), existing);
            reused += 1;
            done += 1;
            progress(done, total);
            continue;
        }
        journal.append(&Record::CopyIntent {
            old: id.to_string(),
            type_key: source.type_key.clone(),
            at: now_secs(),
        })?;
        let blocks = copy_blocks(plan, source, copies)?;
        let new = create_new(backend, plan, source, &blocks).await?;
        journal.append(&Record::Copy {
            old: id.to_string(),
            new: new.to_string(),
        })?;
        log_mentions(journal, plan, source, &new)?;
        copies.insert(id.clone(), new);
        made += 1;
        done += 1;
        progress(done, total);
    }
    Ok((made, reused))
}

/// The copies of collections, made after every other moved object, so each item
/// already has its copy. Logged the same way as `copy_missing`. Returns how many
/// collections were made.
pub(super) async fn copy_collections<B, J, P>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    sources: &[Copyable],
    copies: &mut BTreeMap<ObjectId, ObjectId>,
    progress: &mut P,
) -> Result<usize, ExecError>
where
    B: Backend,
    J: Journal,
    P: FnMut(usize, usize),
{
    let total = plan.to_move.len();
    let mut made = 0;
    for id in plan.to_move.clone() {
        if copies.contains_key(&id) {
            continue;
        }
        let source = source_for(sources, &id)?;
        if source.type_key != "collection" {
            continue;
        }
        journal.append(&Record::CopyIntent {
            old: id.to_string(),
            type_key: source.type_key.clone(),
            at: now_secs(),
        })?;
        let new = collection_copy::create_copy(backend, plan, source, copies).await?;
        journal.append(&Record::Copy {
            old: id.to_string(),
            new: new.to_string(),
        })?;
        copies.insert(id.clone(), new);
        made += 1;
        progress(copies.len(), total);
    }
    Ok(made)
}

/// The id of the copy a moved object gets, by its type. Ordinary objects are created
/// with their scalars, then their blocks are written in order. Files are uploaded
/// (`files::copy_file`).
pub(super) async fn create_new<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    blocks: &[serde_json::Value],
) -> Result<ObjectId, ExecError> {
    if source.type_key == "file" {
        return file_copy::copy_file(backend, &plan.source, &plan.target, source).await;
    }
    if source.type_key == "query" {
        return query_copy::copy_query(backend, plan, source).await;
    }
    let new = backend
        .create_object(
            &plan.target,
            &source.type_key,
            &source.name,
            "",
            &source.scalars,
        )
        .await?;
    if !blocks.is_empty() {
        backend.write_blocks(&plan.target, &new, blocks).await?;
    }
    if let Some(emoji) = &source.icon {
        backend.set_emoji_icon(&plan.target, &new, emoji).await?;
    }
    Ok(new)
}

/// The copy an object already in the target equals. A file is matched by name and
/// bytes (ADR-0037); other objects by their content.
pub(super) async fn existing_copy_for<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    markdown: &str,
) -> Result<Option<ObjectId>, ExecError> {
    if source.type_key == "file" {
        return same_file_in_target(backend, plan, source).await;
    }
    existing_copy(backend, &plan.target, source, markdown).await
}
