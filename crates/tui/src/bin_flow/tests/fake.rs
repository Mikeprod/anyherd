use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use anyherd_backend::{Backend, BackendError, Result};
use anyherd_core::mention::Mention;
use anyherd_core::plan::Node;
use anyherd_core::schema::PropertyDef;
use anyherd_core::{ObjectId, ObjectSummary, ObjectType, Property, PropertyValue, Space, SpaceId};

/// Records every restore and delete call. Ids in `not_created` answer 403
/// `not_created_by_this_key` on a permanent delete; ids in `fail` answer a plain error.
/// `statuses` gives the HTTP status a read of (space, id) answers with. `archived`
/// lists the (space, id) pairs in that space's Bin.
#[derive(Default)]
pub struct Fake {
    pub calls: Mutex<Vec<String>>,
    pub not_created: Vec<String>,
    pub fail: Vec<String>,
    pub statuses: Vec<(String, String, u16)>,
    pub archived: Vec<(String, String)>,
}

impl Fake {
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

fn unused() -> BackendError {
    BackendError::Config("not used by the Bin tests".into())
}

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
        space: &SpaceId,
        id: &ObjectId,
        _reference_keys: &BTreeSet<String>,
    ) -> Result<Node> {
        match self
            .statuses
            .iter()
            .find(|(s, i, _)| s == space.as_str() && i == id.as_str())
        {
            Some((_, _, status)) => Err(BackendError::Status {
                status: *status,
                message: "test answer".into(),
            }),
            None => Err(unused()),
        }
    }
    async fn object_archived(&self, space: &SpaceId, id: &ObjectId) -> Result<bool> {
        if let Some((_, _, status)) = self
            .statuses
            .iter()
            .find(|(s, i, _)| s == space.as_str() && i == id.as_str())
        {
            return Err(BackendError::Status {
                status: *status,
                message: "test answer".into(),
            });
        }
        Ok(self
            .archived
            .iter()
            .any(|(s, i)| s == space.as_str() && i == id.as_str()))
    }
    async fn object_property_refs(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _keys: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<ObjectId>>> {
        Err(unused())
    }
    async fn object_body_links(&self, _space: &SpaceId, _id: &ObjectId) -> Result<Vec<ObjectId>> {
        Err(unused())
    }
    async fn object_mentions(&self, _space: &SpaceId, _id: &ObjectId) -> Result<Vec<Mention>> {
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
        _properties: &[anyherd_core::schema::PropertyDef],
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
    async fn place_body_link(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _token: &str,
        _target: &ObjectId,
        _style: &anyherd_core::body_link::LinkStyle,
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
    async fn restore_object(&self, _space: &SpaceId, id: &ObjectId) -> Result<()> {
        self.calls.lock().unwrap().push(format!("restore {id}"));
        if self.fail.iter().any(|f| f == id.as_str()) {
            return Err(BackendError::Config("restore refused".into()));
        }
        Ok(())
    }
    async fn delete_object(&self, _space: &SpaceId, id: &ObjectId, permanent: bool) -> Result<()> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("delete {id} permanent={permanent}"));
        if self.not_created.iter().any(|f| f == id.as_str()) {
            return Err(BackendError::NotCreatedByKey);
        }
        if self.fail.iter().any(|f| f == id.as_str()) {
            return Err(BackendError::Config("delete refused".into()));
        }
        Ok(())
    }
}
