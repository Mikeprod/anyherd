use std::collections::BTreeSet;

use anyterm_backend::{Backend, BackendError};

use anyterm_core::body_link::{gone_links, gone_note, mention_in_bin_note};
use anyterm_core::{ObjectId, SpaceId};

#[cfg(test)]
mod tests;

/// Where a link or mention points. A mention can point at an object of another
/// space, which a read in `space` answers with 404. Then the other opened spaces
/// are asked for the same id. An object deleted for good answers 410: it is `Gone`.
pub(super) enum Located {
    Here(String),
    Elsewhere { name: String, space: String },
    Unknown,
    Gone,
}

pub(super) async fn locate<B: Backend>(
    backend: &B,
    space: &SpaceId,
    target: &ObjectId,
    others: &[(SpaceId, String)],
) -> Result<Located, BackendError> {
    match backend.object_node(space, target, &BTreeSet::new()).await {
        Ok(node) => Ok(Located::Here(node.name)),
        Err(error) if error.is_gone() => Ok(Located::Gone),
        Err(error) if error.is_not_found() => {
            for (other, other_name) in others {
                match backend.object_node(other, target, &BTreeSet::new()).await {
                    Ok(node) => {
                        return Ok(Located::Elsewhere {
                            name: node.name,
                            space: other_name.clone(),
                        })
                    }
                    Err(error) if error.is_not_found() => continue,
                    // Deleted for good is the same answer in every space: it is gone.
                    Err(error) if error.is_gone() => return Ok(Located::Gone),
                    Err(error) => return Err(error),
                }
            }
            Ok(Located::Unknown)
        }
        Err(error) => Err(error),
    }
}

/// The name a link shows, with the space it was found in when that is not `space`.
pub(super) fn label(located: &Located) -> String {
    match located {
        Located::Here(name) => name.clone(),
        Located::Elsewhere { name, space } => format!("{name} (in {space})"),
        Located::Unknown => "(not in the spaces opened)".to_owned(),
        Located::Gone => "(gone)".to_owned(),
    }
}

/// Whether `target` is in the Bin of the space it is found in. The spaces are asked in
/// the order `locate` asks them. An object deleted for good, or in no opened space, is
/// not in a Bin.
pub(super) async fn in_bin<B: Backend>(
    backend: &B,
    space: &SpaceId,
    target: &ObjectId,
    others: &[(SpaceId, String)],
) -> Result<bool, BackendError> {
    let spaces = std::iter::once(space).chain(others.iter().map(|(other, _)| other));
    for candidate in spaces {
        match backend.object_archived(candidate, target).await {
            Ok(archived) => return Ok(archived),
            Err(error) if error.is_not_found() => continue,
            Err(error) if error.is_gone() => return Ok(false),
            Err(error) => return Err(error),
        }
    }
    Ok(false)
}

/// The ids among `ids` that are in the Bin, each asked once.
pub(super) async fn archived_of<B: Backend>(
    backend: &B,
    space: &SpaceId,
    others: &[(SpaceId, String)],
    ids: &[ObjectId],
) -> Result<Vec<ObjectId>, BackendError> {
    let unique: BTreeSet<&ObjectId> = ids.iter().collect();
    let mut archived = Vec::new();
    for id in unique {
        if in_bin(backend, space, id, others).await? {
            archived.push(id.clone());
        }
    }
    Ok(archived)
}

/// The body with each mention that points outside `space` in italics, naming the
/// space it is in, and `in Bin` when that object is in the Bin. Mentions of objects in
/// `space` are left as they are.
pub(super) async fn mark_other_space_mentions<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
    others: &[(SpaceId, String)],
    body: &str,
) -> Result<String, BackendError> {
    let mut marks = Vec::new();
    for mention in backend.object_mentions(space, id).await? {
        let shown = match locate(backend, space, &mention.object, others).await? {
            Located::Here(_) => mention.text.clone(),
            Located::Elsewhere { space: other, .. } => {
                let note = if in_bin(backend, space, &mention.object, others).await? {
                    mention_in_bin_note()
                } else {
                    String::new()
                };
                format!("*{} (in {other})*{note}", mention.text)
            }
            Located::Unknown => format!("*{} (not in the spaces opened)*", mention.text),
            Located::Gone => format!("{} {}", mention.text, gone_note()),
        };
        marks.push((mention.text, shown));
    }
    Ok(anyterm_core::mention::mark(body, &marks))
}

/// The body with a link line for each body link the markdown does not name. A link
/// block to an object in another space is left out of the markdown read, so it is
/// placed after the text block that comes before it in the block read, labelled as
/// `locate` labels it.
pub(super) async fn append_missing_links<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
    others: &[(SpaceId, String)],
    body: &str,
) -> Result<String, BackendError> {
    let mut missing = Vec::new();
    for target in backend.object_body_links(space, id).await? {
        if body.contains(&format!("objectId={target}")) {
            continue;
        }
        let label = match locate(backend, space, &target, others).await? {
            Located::Gone => gone_note(),
            located => label(&located),
        };
        missing.push((target, label));
    }
    let blocks = backend.object_body_blocks(space, id).await?;
    Ok(anyterm_core::body_link::place_unseen(
        body, &blocks, &missing,
    ))
}

/// The body with the name of each link block to an object deleted for good replaced
/// by the gone note. The link block's note is added after this, by `tag`.
pub(super) async fn mark_gone_links<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
    others: &[(SpaceId, String)],
    body: &str,
) -> Result<String, BackendError> {
    let mut gone = Vec::new();
    for target in backend.object_body_links(space, id).await? {
        if matches!(
            locate(backend, space, &target, others).await?,
            Located::Gone
        ) {
            gone.push(target);
        }
    }
    Ok(gone_links(body, &gone))
}
