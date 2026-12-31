use super::{json, HttpBackend};

use crate::dto::{defined_keys, property_value_from_json, ObjectProperties};
use crate::error::{BackendError, Result};
use anyherd_core::plan::Node;
use anyherd_core::{ObjectId, PropertyValue, SpaceId};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
impl HttpBackend {
    /// The template's type and blocks, read with full block ids so a create can
    /// reuse them (`docs/API-NOTES.md`, "Template copy, live").
    pub(super) async fn read_template(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<crate::TemplateDocument> {
        let document: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties,blocks&ids=full"
            ))
            .await?;
        Ok(crate::TemplateDocument {
            template_for: document
                .get("template_for")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            blocks: document.get("blocks").cloned().unwrap_or_else(|| json!([])),
        })
    }

    /// The default template of a type: the row the templates list marks `default`.
    pub(super) async fn template_default(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> Result<Option<ObjectId>> {
        let rows: Vec<crate::dto::TemplateRow> = self
            .paged_all(
                &format!("/v2/spaces/{space}/templates?type={type_key}"),
                None,
            )
            .await?;
        Ok(rows
            .into_iter()
            .find(|row| row.default)
            .map(|row| ObjectId::new(row.id)))
    }

    pub(super) async fn object_markdown(
        &self,
        space: &SpaceId,
        id: &anyherd_core::ObjectId,
    ) -> Result<String> {
        // `format=md` asks for the read-only Markdown rendering (spec, "Objects").
        // The live response is a JSON envelope, `{"id","type","markdown"}`
        // (`docs/API-NOTES.md`, "Markdown read, live"). Only `markdown` is the body.
        let envelope: Value = self
            .get_json(&format!("/v2/spaces/{space}/objects/{id}?format=md"))
            .await?;
        envelope
            .get("markdown")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                BackendError::Config("the markdown response has no markdown field".into())
            })
    }

    pub(super) async fn object_property_refs(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        keys: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<ObjectId>>> {
        let document: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties"
            ))
            .await?;
        Ok(crate::links::property_refs_by_key(&document, keys))
    }

    pub(super) async fn object_mentions(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<Vec<anyherd_core::mention::Mention>> {
        let document: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties,blocks"
            ))
            .await?;
        Ok(crate::links::mentions_from_read(&document))
    }

    pub(super) async fn object_body_links(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<Vec<ObjectId>> {
        let document: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties,blocks"
            ))
            .await?;
        Ok(crate::links::body_links_from_read(&document))
    }

    /// The blocks of an object, for a copy: each as read, without its id
    /// (`links::blocks_for_copy`). Read with the blocks alone.
    pub(super) async fn object_blocks(&self, space: &SpaceId, id: &ObjectId) -> Result<Vec<Value>> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/objects/{id}?include=blocks"))
            .await?;
        Ok(crate::links::blocks_for_copy(&document))
    }

    /// The emoji of the object's icon, read from its top-level `icon`
    /// (`dto::emoji_icon_of`).
    pub(super) async fn object_emoji_icon(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<Option<String>> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/objects/{id}"))
            .await?;
        Ok(crate::dto::emoji_icon_of(&document))
    }

    pub(super) async fn object_body_blocks(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<Vec<anyherd_core::body_link::Block>> {
        let document: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties,blocks"
            ))
            .await?;
        Ok(crate::links::body_blocks_from_read(&document))
    }

    pub(super) async fn object_body_link_styles(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<BTreeMap<ObjectId, anyherd_core::body_link::LinkStyle>> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/objects/{id}?include=blocks"))
            .await?;
        Ok(crate::links::body_link_styles_from_read(&document))
    }

    pub(super) async fn object_node(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        reference_keys: &BTreeSet<String>,
    ) -> Result<Node> {
        let document: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties,blocks"
            ))
            .await?;
        Ok(crate::links::node_from_read(
            space,
            id,
            &document,
            reference_keys,
        ))
    }

    /// An archived object carries `is_archived: true` in its properties; a restore
    /// removes the key (API-NOTES, "Bin").
    pub(super) async fn object_archived(&self, space: &SpaceId, id: &ObjectId) -> Result<bool> {
        let document: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties"
            ))
            .await?;
        Ok(document["properties"]["is_archived"] == Value::Bool(true))
    }

    pub(super) async fn object_properties(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<BTreeMap<String, PropertyValue>> {
        let row: ObjectProperties = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties"
            ))
            .await?;
        Ok(row
            .properties
            .iter()
            .filter_map(|(key, value)| Some((key.clone(), property_value_from_json(value)?)))
            .collect())
    }

    pub(super) async fn type_property_defs(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> Result<Vec<anyherd_core::schema::PropertyDef>> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/types/{type_key}"))
            .await?;
        Ok(crate::dto::defined_properties(&document))
    }

    /// The type's id (`docs/API-NOTES.md`, "Type id").
    pub(super) async fn type_id(&self, space: &SpaceId, type_key: &str) -> Result<Option<String>> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/types/{type_key}"))
            .await?;
        Ok(crate::dto::type_id_of(&document))
    }

    /// The type's plural name (`type_settings.plural_name`), if it has one.
    pub(super) async fn type_plural_name(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> Result<Option<String>> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/types/{type_key}"))
            .await?;
        Ok(crate::dto::plural_name_of(&document))
    }

    pub(super) async fn type_property_keys(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> Result<Vec<String>> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/types/{type_key}"))
            .await?;
        Ok(defined_keys(&document))
    }
}
