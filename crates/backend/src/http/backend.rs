use super::HttpBackend;

use std::collections::{BTreeMap, BTreeSet};

use anyherd_core::access::KeyAccess;
use anyherd_core::plan::Node;
use anyherd_core::schema::PropertyDef;

use anyherd_core::{ObjectId, ObjectSummary, ObjectType, Property, PropertyValue, Space, SpaceId};

use serde_json::Value;

use crate::error::Result;

use crate::{Backend, QueryDefinition};

impl Backend for HttpBackend {
    async fn spaces(&self) -> Result<Vec<Space>> {
        Self::spaces(self).await
    }

    async fn key_access(&self) -> Result<KeyAccess> {
        Self::key_access(self).await
    }

    async fn shared_role(&self, space: &SpaceId) -> Result<Option<String>> {
        Self::shared_role(self, space).await
    }

    async fn objects(&self, space: &SpaceId, type_key: Option<&str>) -> Result<Vec<ObjectSummary>> {
        Self::objects(self, space, type_key).await
    }

    async fn objects_page(
        &self,
        space: &SpaceId,
        type_key: Option<&str>,
        offset: usize,
    ) -> Result<crate::ObjectPage> {
        Self::objects_page(self, space, type_key, offset).await
    }

    async fn archived_objects(&self, space: &SpaceId) -> Result<Vec<ObjectSummary>> {
        Self::archived_objects(self, space).await
    }

    async fn referrers(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        keys: &BTreeSet<String>,
    ) -> Result<Vec<ObjectSummary>> {
        Self::referrers(self, space, id, keys).await
    }

    async fn types(&self, space: &SpaceId) -> Result<Vec<ObjectType>> {
        Self::types(self, space).await
    }

    async fn object_markdown(
        &self,
        space: &SpaceId,
        id: &anyherd_core::ObjectId,
    ) -> Result<String> {
        Self::object_markdown(self, space, id).await
    }

    async fn properties(&self, space: &SpaceId) -> Result<Vec<Property>> {
        Self::properties(self, space).await
    }

    async fn object_property_refs(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        keys: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<ObjectId>>> {
        Self::object_property_refs(self, space, id, keys).await
    }

    async fn object_mentions(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<Vec<anyherd_core::mention::Mention>> {
        Self::object_mentions(self, space, id).await
    }

    async fn object_body_links(&self, space: &SpaceId, id: &ObjectId) -> Result<Vec<ObjectId>> {
        Self::object_body_links(self, space, id).await
    }
    async fn object_blocks(&self, space: &SpaceId, id: &ObjectId) -> Result<Vec<Value>> {
        Self::object_blocks(self, space, id).await
    }
    async fn write_blocks(&self, space: &SpaceId, id: &ObjectId, blocks: &[Value]) -> Result<()> {
        Self::write_blocks(self, space, id, blocks).await
    }
    async fn object_emoji_icon(&self, space: &SpaceId, id: &ObjectId) -> Result<Option<String>> {
        Self::object_emoji_icon(self, space, id).await
    }
    async fn set_emoji_icon(&self, space: &SpaceId, id: &ObjectId, emoji: &str) -> Result<()> {
        Self::set_emoji_icon(self, space, id, emoji).await
    }

    async fn object_body_blocks(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<Vec<anyherd_core::body_link::Block>> {
        Self::object_body_blocks(self, space, id).await
    }

    async fn object_node(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        reference_keys: &BTreeSet<String>,
    ) -> Result<Node> {
        Self::object_node(self, space, id, reference_keys).await
    }

    /// An archived object carries `is_archived: true` in its properties; a restore
    /// removes the key (API-NOTES, "Bin").
    async fn object_archived(&self, space: &SpaceId, id: &ObjectId) -> Result<bool> {
        Self::object_archived(self, space, id).await
    }

    async fn delete_object(&self, space: &SpaceId, id: &ObjectId, permanent: bool) -> Result<()> {
        Self::delete_object(self, space, id, permanent).await
    }

    async fn restore_object(&self, space: &SpaceId, id: &ObjectId) -> Result<()> {
        Self::restore_object(self, space, id).await
    }

    async fn read_template(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<crate::TemplateDocument> {
        Self::read_template(self, space, id).await
    }

    async fn template_default(&self, space: &SpaceId, type_key: &str) -> Result<Option<ObjectId>> {
        Self::template_default(self, space, type_key).await
    }

    async fn create_template(
        &self,
        space: &SpaceId,
        template_for: &str,
        name: &str,
        properties: &BTreeMap<String, PropertyValue>,
        blocks: &Value,
    ) -> Result<ObjectId> {
        Self::create_template(self, space, template_for, name, properties, blocks).await
    }

    async fn set_default_template(
        &self,
        space: &SpaceId,
        type_key: &str,
        id: &ObjectId,
    ) -> Result<()> {
        Self::set_default_template(self, space, type_key, id).await
    }

    async fn object_properties(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<BTreeMap<String, PropertyValue>> {
        Self::object_properties(self, space, id).await
    }

    async fn type_property_defs(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> Result<Vec<anyherd_core::schema::PropertyDef>> {
        Self::type_property_defs(self, space, type_key).await
    }

    async fn type_property_keys(&self, space: &SpaceId, type_key: &str) -> Result<Vec<String>> {
        Self::type_property_keys(self, space, type_key).await
    }

    async fn set_property(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        key: &str,
        value: &PropertyValue,
    ) -> Result<Vec<String>> {
        Self::set_property(self, space, id, key, value).await
    }

    async fn create_property(&self, space: &SpaceId, key: &str, format: &str) -> Result<()> {
        Self::create_property(self, space, key, format).await
    }

    async fn create_type(
        &self,
        space: &SpaceId,
        key: &str,
        name: &str,
        properties: &[PropertyDef],
        plural_name: Option<&str>,
    ) -> Result<()> {
        Self::create_type(self, space, key, name, properties, plural_name).await
    }

    async fn type_id(&self, space: &SpaceId, type_key: &str) -> Result<Option<String>> {
        Self::type_id(self, space, type_key).await
    }

    async fn type_plural_name(&self, space: &SpaceId, type_key: &str) -> Result<Option<String>> {
        Self::type_plural_name(self, space, type_key).await
    }

    async fn add_type_property(
        &self,
        space: &SpaceId,
        type_key: &str,
        key: &str,
        format: &str,
        section: Option<&str>,
    ) -> Result<()> {
        Self::add_type_property(self, space, type_key, key, format, section).await
    }

    async fn create_object(
        &self,
        space: &SpaceId,
        type_key: &str,
        name: &str,
        markdown: &str,
        properties: &BTreeMap<String, PropertyValue>,
    ) -> Result<ObjectId> {
        Self::create_object(self, space, type_key, name, markdown, properties).await
    }

    async fn object_body_link_styles(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<BTreeMap<ObjectId, anyherd_core::body_link::LinkStyle>> {
        Self::object_body_link_styles(self, space, id).await
    }

    async fn place_body_link(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        token: &str,
        target: &ObjectId,
        style: &anyherd_core::body_link::LinkStyle,
    ) -> Result<()> {
        Self::place_body_link(self, space, id, token, target, style).await
    }

    async fn set_references(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        key: &str,
        ids: &[ObjectId],
    ) -> Result<()> {
        Self::set_references(self, space, id, key, ids).await
    }

    /// `GET .../files/{id}/content`. The file object's id is the file id here, as the
    /// live file test confirmed (`crates/move/tests/live_kinds.rs`).
    async fn download_file(&self, space: &SpaceId, id: &ObjectId) -> Result<Vec<u8>> {
        Self::download_file(self, space, id).await
    }

    /// `POST .../files` with the bytes as the `file` part. The reqwest build has no
    /// multipart feature, so the body is written by `multipart_file`.
    async fn upload_file(&self, space: &SpaceId, name: &str, data: &[u8]) -> Result<ObjectId> {
        Self::upload_file(self, space, name, data).await
    }

    async fn collection_items(&self, space: &SpaceId, id: &ObjectId) -> Result<Vec<ObjectId>> {
        Self::collection_items(self, space, id).await
    }

    async fn create_collection(
        &self,
        space: &SpaceId,
        name: &str,
        items: &[ObjectId],
    ) -> Result<ObjectId> {
        Self::create_collection(self, space, name, items).await
    }

    /// The type a query lists (`query_source.types`, read from the object) and the
    /// filters of its first view (`GET .../queries/{id}/views`). `docs/API-NOTES.md`,
    /// "Query spike, live".
    async fn query_definition(&self, space: &SpaceId, id: &ObjectId) -> Result<QueryDefinition> {
        Self::query_definition(self, space, id).await
    }

    /// `POST .../queries` with the name, the type key and the filters.
    async fn create_query(
        &self,
        space: &SpaceId,
        name: &str,
        type_key: &str,
        filters: &[Value],
    ) -> Result<ObjectId> {
        Self::create_query(self, space, name, type_key, filters).await
    }
}
