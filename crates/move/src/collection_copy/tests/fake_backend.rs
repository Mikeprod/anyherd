use super::*;

use std::collections::BTreeMap;

use anyterm_backend::Backend;

use anyterm_core::ObjectId;

use std::collections::BTreeSet;

use anyterm_backend::{BackendError, Result};

use anyterm_core::mention::Mention;

use anyterm_core::plan::Node;

use anyterm_core::schema::PropertyDef;

use anyterm_core::{ObjectSummary, ObjectType, Property, PropertyValue, Space, SpaceId};

impl Backend for Fake {
    async fn spaces(&self) -> Result<Vec<Space>> {
        Err(unused())
    }
    async fn objects(
        &self,
        _space: &SpaceId,
        _type_key: Option<&str>,
    ) -> Result<Vec<ObjectSummary>> {
        Err(unused())
    }
    async fn archived_objects(&self, _space: &SpaceId) -> Result<Vec<ObjectSummary>> {
        Err(unused())
    }
    async fn types(&self, _space: &SpaceId) -> Result<Vec<ObjectType>> {
        Err(unused())
    }
    async fn object_markdown(&self, _space: &SpaceId, _id: &ObjectId) -> Result<String> {
        Err(unused())
    }
    async fn properties(&self, _space: &SpaceId) -> Result<Vec<Property>> {
        Err(unused())
    }
    async fn object_properties(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> Result<BTreeMap<String, PropertyValue>> {
        Err(unused())
    }
    async fn object_node(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _reference_keys: &BTreeSet<String>,
    ) -> Result<Node> {
        Err(unused())
    }
    async fn object_body_links(&self, _space: &SpaceId, _id: &ObjectId) -> Result<Vec<ObjectId>> {
        Err(unused())
    }
    async fn object_mentions(&self, _space: &SpaceId, _id: &ObjectId) -> Result<Vec<Mention>> {
        Err(unused())
    }
    async fn object_property_refs(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _keys: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<ObjectId>>> {
        Err(unused())
    }
    async fn type_property_defs(
        &self,
        _space: &SpaceId,
        _type_key: &str,
    ) -> Result<Vec<PropertyDef>> {
        Err(unused())
    }
    async fn type_property_keys(&self, _space: &SpaceId, _type_key: &str) -> Result<Vec<String>> {
        Err(unused())
    }
    async fn set_property(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _key: &str,
        _value: &PropertyValue,
    ) -> Result<Vec<String>> {
        Err(unused())
    }
    async fn create_property(&self, _space: &SpaceId, _key: &str, _format: &str) -> Result<()> {
        Err(unused())
    }
    async fn create_type(
        &self,
        _space: &SpaceId,
        _key: &str,
        _name: &str,
        _properties: &[anyterm_core::schema::PropertyDef],
        _plural_name: Option<&str>,
    ) -> Result<()> {
        Err(unused())
    }
    async fn type_plural_name(&self, _space: &SpaceId, _type_key: &str) -> Result<Option<String>> {
        Err(unused())
    }

    async fn add_type_property(
        &self,
        _space: &SpaceId,
        _type_key: &str,
        _key: &str,
        _format: &str,
        _section: Option<&str>,
    ) -> Result<()> {
        Err(unused())
    }
    async fn create_object(
        &self,
        _space: &SpaceId,
        _type_key: &str,
        _name: &str,
        _markdown: &str,
        _properties: &BTreeMap<String, PropertyValue>,
    ) -> Result<ObjectId> {
        Err(unused())
    }
    async fn referrers(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _keys: &BTreeSet<String>,
    ) -> Result<Vec<ObjectSummary>> {
        Err(unused())
    }
    async fn place_body_link(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _token: &str,
        _target: &ObjectId,
        _style: &anyterm_core::body_link::LinkStyle,
    ) -> Result<()> {
        Err(unused())
    }
    async fn set_references(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _key: &str,
        _ids: &[ObjectId],
    ) -> Result<()> {
        Err(unused())
    }
    async fn collection_items(&self, _space: &SpaceId, id: &ObjectId) -> Result<Vec<ObjectId>> {
        let state = self.state.lock().unwrap();
        state
            .made
            .get(id)
            .map(|(_, items)| items.clone())
            .ok_or_else(|| BackendError::Config(format!("no collection {id}")))
    }
    async fn create_collection(
        &self,
        _space: &SpaceId,
        name: &str,
        items: &[ObjectId],
    ) -> Result<ObjectId> {
        let mut state = self.state.lock().unwrap();
        state.next += 1;
        let new = id(&format!("new-{}", state.next));
        state
            .made
            .insert(new.clone(), (name.to_owned(), items.to_vec()));
        Ok(new)
    }
}
