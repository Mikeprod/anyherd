use super::*;

use anyherd_backend::{Backend, BackendError};

use anyherd_core::{ObjectId, Property, PropertyValue, SpaceId};

use anyherd_move::ExecError;

use crate::markdown;

use crate::state::{Detail, Related};

use crate::update::{Msg, ObjectFailure};

/// Each object as a planner node, with the space's outgoing reference keys, and
/// the ids of those in the Bin. An id the space answers 404 for is reported as
/// missing, and one it answers 410 for as gone, rather than failing the read: the
/// planner decides what each may be.
pub(super) async fn read_move_nodes<B: Backend>(
    backend: &B,
    space: &SpaceId,
    ids: &[ObjectId],
) -> Result<MoveNodes, ObjectFailure> {
    let definitions = backend
        .properties(space)
        .await
        .map_err(|error| ObjectFailure {
            object: None,
            text: error.to_string(),
        })?;
    let keys = anyherd_core::props::reference_keys(&definitions);
    let mut nodes = Vec::with_capacity(ids.len());
    let mut archived = Vec::new();
    let mut by_object = Vec::with_capacity(ids.len());
    let mut missing = Vec::new();
    let mut gone = Vec::new();
    for id in ids {
        let node = match anyherd_move::input::move_node(backend, space, id, &keys).await {
            Ok(node) => node,
            Err(ExecError::Backend(error)) if error.is_not_found() => {
                missing.push(id.clone());
                continue;
            }
            Err(ExecError::Backend(error)) if error.is_gone() => {
                gone.push(id.clone());
                continue;
            }
            Err(error) => return Err(failure_on(id, error)),
        };
        if backend
            .object_archived(space, id)
            .await
            .map_err(|error| failure_on(id, error))?
        {
            archived.push(id.clone());
        }
        let links = anyherd_move::input::links_of(backend, space, id, &keys)
            .await
            .map_err(|error| failure_on(id, error))?;
        by_object.push((id.clone(), links));
        nodes.push(node);
    }
    Ok((nodes, archived, by_object, missing, gone))
}

/// The failure of a read for one object, with the object named.
fn failure_on(id: &ObjectId, error: impl std::fmt::Display) -> ObjectFailure {
    ObjectFailure {
        object: Some(id.clone()),
        text: error.to_string(),
    }
}

/// What `read_move_nodes` reads: the nodes, the archived ids, each object's
/// links to its targets, the ids the space did not find, and the ids deleted for good.
pub(super) type MoveNodes = (
    Vec<anyherd_core::plan::Node>,
    Vec<ObjectId>,
    Vec<(ObjectId, Vec<(ObjectId, anyherd_core::plan::Via)>)>,
    Vec<ObjectId>,
    Vec<ObjectId>,
);

/// The label of each id: the start of its body. An object that cannot be read has
/// no label and is left out, so its row shows the fallback.
pub(super) async fn load_labels<B: Backend>(
    backend: &B,
    space: &SpaceId,
    ids: &[ObjectId],
) -> Vec<(ObjectId, String)> {
    let mut labels = Vec::new();
    for id in ids {
        if let Ok(markdown) = backend.object_markdown(space, id).await {
            if let Some(label) =
                anyherd_core::snippet::label(&markdown, anyherd_core::snippet::LABEL_CHARS)
            {
                labels.push((id.clone(), label));
            }
        }
    }
    labels
}

/// The space's properties, and the defined keys of each type.
/// The preview of one object: its Markdown split into the description (its
/// `description` property) and the body, plus the objects it links to, the objects
/// that link to it, and the ids the ids view shows.
pub(super) async fn load_detail<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
    others: &[(SpaceId, String)],
) -> Result<Detail, BackendError> {
    let markdown = backend.object_markdown(space, id).await?;
    let properties = backend.object_properties(space, id).await?;
    let description = match properties.get("description") {
        Some(PropertyValue::Text(text)) if !text.trim().is_empty() => Some(text.trim().to_owned()),
        _ => None,
    };
    let done = matches!(properties.get("done"), Some(PropertyValue::Checkbox(true)));
    let body = markdown::body_without_title_and_description(&markdown, description.as_deref());

    let keys = anyherd_core::props::reference_keys(&backend.properties(space).await?);
    let node = backend.object_node(space, id, &keys).await?;
    // The id is an extra: a type that cannot be read must not stop the preview.
    let type_id = backend
        .type_id(space, &node.type_key)
        .await
        .unwrap_or_default();
    let mut links = Vec::new();
    for target in node.refs {
        let name = label(&locate(backend, space, &target, others).await?);
        links.push(Related { id: target, name });
    }
    let body = mark_other_space_mentions(backend, space, id, others, &body).await?;
    let body = append_missing_links(backend, space, id, others, &body).await?;
    let body = mark_gone_links(backend, space, id, others, &body).await?;
    let mentions: Vec<ObjectId> = backend
        .object_mentions(space, id)
        .await?
        .into_iter()
        .map(|mention| mention.object)
        .collect();
    let blocks = backend.object_body_links(space, id).await?;
    let targets: Vec<ObjectId> = mentions.iter().chain(&blocks).cloned().collect();
    let archived = archived_of(backend, space, others, &targets).await?;
    let body = anyherd_core::body_link::tag(&body, &mentions, &blocks, &archived);
    let backlinks = backend
        .referrers(space, id, &keys)
        .await?
        .into_iter()
        .map(|object| Related {
            id: object.id,
            name: object.name,
        })
        .collect();
    Ok(Detail {
        type_id,
        property_keys: properties.into_keys().collect(),
        links,
        backlinks,
        description,
        done,
        body,
    })
}

pub(super) async fn load_choices<B: Backend>(
    backend: &B,
    space: &SpaceId,
    type_keys: &[String],
) -> Result<(Vec<Property>, Vec<Vec<String>>), String> {
    let properties = backend
        .properties(space)
        .await
        .map_err(|error| error.to_string())?;
    let mut type_lists = Vec::with_capacity(type_keys.len());
    for type_key in type_keys {
        let keys = backend
            .type_property_keys(space, type_key)
            .await
            .map_err(|error| error.to_string())?;
        type_lists.push(keys);
    }
    Ok((properties, type_lists))
}

/// The value of `key` on each target, `None` where it is not set.
pub(super) async fn read_values<B: Backend>(
    backend: &B,
    space: &SpaceId,
    key: &str,
    targets: &[ObjectId],
) -> Result<Vec<(ObjectId, Option<PropertyValue>)>, ObjectFailure> {
    let mut current = Vec::with_capacity(targets.len());
    for id in targets {
        let values = backend
            .object_properties(space, id)
            .await
            .map_err(|error| ObjectFailure {
                object: Some(id.clone()),
                text: error.to_string(),
            })?;
        current.push((id.clone(), values.get(key).cloned()));
    }
    Ok(current)
}

/// Writes one object at a time and stops at the first failure, reporting how far it got.
pub(super) async fn write_values<B: Backend>(
    backend: &B,
    space: &SpaceId,
    key: String,
    value: &PropertyValue,
    ids: &[ObjectId],
) -> Msg {
    let total = ids.len();
    let mut warnings = Vec::new();
    for (written, id) in ids.iter().enumerate() {
        match backend.set_property(space, id, &key, value).await {
            Ok(found) => warnings.extend(found),
            Err(error) => {
                return Msg::PropertyWritten {
                    key,
                    total,
                    written,
                    error: Some(error.to_string()),
                    failed_on: Some(id.clone()),
                    warnings,
                }
            }
        }
    }
    Msg::PropertyWritten {
        key,
        total,
        written: total,
        error: None,
        failed_on: None,
        warnings,
    }
}

#[cfg(test)]
mod tests;
