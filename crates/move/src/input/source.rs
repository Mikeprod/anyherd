use super::add_members;

use std::collections::{BTreeMap, BTreeSet};

use anyterm_backend::Backend;

use anyterm_core::plan::{Node, Plan};

use anyterm_core::props;

use anyterm_core::{body_link, mention};

use anyterm_core::{ObjectId, PropertyValue, SpaceId};

use crate::exec::{has_markdown_body, Copyable, ExecError, TemplateData};

/// The `objects`-format keys of a space that hold outgoing references.
pub async fn reference_keys<B: Backend>(
    backend: &B,
    space: &SpaceId,
) -> Result<BTreeSet<String>, ExecError> {
    Ok(props::reference_keys(&backend.properties(space).await?))
}

/// The planner's node for one source object, read the same way as the executor
/// reads it: a collection's members count as its references. The review uses it,
/// so the dependencies it lists match the ones the executor checks.
pub async fn move_node<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
    keys: &BTreeSet<String>,
) -> Result<Node, ExecError> {
    let mut node = backend.object_node(space, id, keys).await?;
    if node.type_key == "collection" {
        add_members(&mut node, backend.collection_items(space, id).await?);
    }
    Ok(node)
}

/// One object as the executor copies it. References are read one property at a
/// time, so each key's ids are known apart from the others.
pub async fn read_copyable<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
    keys: &BTreeSet<String>,
) -> Result<Copyable, ExecError> {
    let node = backend.object_node(space, id, keys).await?;
    let has_body = has_markdown_body(&node.type_key);
    let members = if node.type_key == "collection" {
        backend.collection_items(space, id).await?
    } else {
        Vec::new()
    };
    let mentions = if has_body {
        backend.object_mentions(space, id).await?
    } else {
        Vec::new()
    };
    // Read apart from `object_node`, which also merges the mentions: a target that is
    // both a body link and a mention is still a body link.
    let body_links = backend.object_body_links(space, id).await?;
    let references = backend.object_property_refs(space, id, keys).await?;
    let scalars = read_scalars(backend, space, id).await?;
    let description = match scalars.get("description") {
        Some(PropertyValue::Text(text)) => Some(text.as_str()),
        _ => None,
    };
    let markdown = if has_body {
        let read = mention::unlink(&backend.object_markdown(space, id).await?, &mentions);
        let read = body_link::mark(&read, &body_links);
        body_link::content_of(&read, &node.name, description)
    } else {
        String::new()
    };
    let blocks = if has_body {
        backend.object_blocks(space, id).await?
    } else {
        Vec::new()
    };
    let template = if node.type_key == "template" {
        Some(read_template_data(backend, space, id).await?)
    } else {
        None
    };
    let icon = backend.object_emoji_icon(space, id).await?;
    Ok(Copyable {
        id: id.clone(),
        type_key: node.type_key,
        name: node.name,
        markdown,
        blocks,
        scalars,
        references,
        body_links,
        mentions,
        members,
        template,
        icon,
    })
}

/// The writable scalar properties of an object, by key: the ones a copy sets by value.
/// The name, the API-owned properties and the values that are not scalars are left out.
async fn read_scalars<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
) -> Result<BTreeMap<String, PropertyValue>, ExecError> {
    let defs = backend.properties(space).await?;
    let scalars = backend
        .object_properties(space, id)
        .await?
        .into_iter()
        .filter(|(key, value)| {
            key.as_str() != "name"
                && !props::is_api_owned_property(key)
                && !matches!(value, PropertyValue::Other(_))
                && defs
                    .iter()
                    .any(|def| def.key == *key && props::is_writable_format(&def.format))
        })
        .collect();
    Ok(scalars)
}

/// A template's type, blocks, and whether it is the default of its type in `space`.
async fn read_template_data<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
) -> Result<TemplateData, ExecError> {
    let document = backend.read_template(space, id).await?;
    let default = backend
        .template_default(space, &document.template_for)
        .await?;
    Ok(TemplateData {
        is_default: default.as_ref() == Some(id),
        template_for: document.template_for,
        blocks: document.blocks,
    })
}

/// The data the executor copies for each object the plan moves, read from
/// `source`. Unlike `build_plan`, this keeps the plan as the user decided it.
pub async fn read_sources<B: Backend>(
    backend: &B,
    source: &SpaceId,
    plan: &Plan,
) -> Result<Vec<Copyable>, ExecError> {
    let keys = reference_keys(backend, source).await?;
    let mut sources = Vec::with_capacity(plan.to_move.len());
    for id in &plan.to_move {
        let copyable = read_copyable(backend, source, id, &keys)
            .await
            .map_err(|error| error.for_object(id))?;
        sources.push(copyable);
    }
    Ok(sources)
}
