use super::*;

use std::collections::{BTreeMap, BTreeSet};

use anyherd_backend::{Backend, BackendError};

use anyherd_core::mention::Mention;

use anyherd_core::{ObjectId, PropertyValue, SpaceId};

use anyherd_backend::Result;

use anyherd_core::plan::Node;

use anyherd_core::schema::PropertyDef;

use anyherd_core::{ObjectSummary, ObjectType, Property, Space};

impl Backend for Fake {
    async fn spaces(&self) -> Result<Vec<Space>> {
        Err(unused())
    }
    async fn archived_objects(&self, space: &SpaceId) -> Result<Vec<ObjectSummary>> {
        let state = self.state.lock().unwrap();
        Ok(state
            .nodes
            .values()
            .filter(|node| &node.space == space && state.bin.contains(&node.id))
            .map(|node| ObjectSummary {
                id: node.id.clone(),
                space: node.space.clone(),
                name: node.name.clone(),
                type_key: node.type_key.clone(),
                template_for: None,
                template_default: false,
            })
            .collect())
    }
    async fn collection_items(&self, _space: &SpaceId, id: &ObjectId) -> Result<Vec<ObjectId>> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .collections
            .get(id)
            .cloned()
            .unwrap_or_default())
    }
    async fn objects(&self, space: &SpaceId, type_key: Option<&str>) -> Result<Vec<ObjectSummary>> {
        let state = self.state.lock().unwrap();
        Ok(state
            .nodes
            .values()
            .filter(|node| &node.space == space)
            .filter(|node| !state.bin.contains(&node.id))
            .filter(|node| type_key.is_none_or(|key| key == node.type_key))
            .map(|node| ObjectSummary {
                id: node.id.clone(),
                space: node.space.clone(),
                name: node.name.clone(),
                type_key: node.type_key.clone(),
                template_for: state
                    .template_docs
                    .get(&node.id)
                    .map(|(for_type, _)| for_type.clone()),
                template_default: state
                    .template_docs
                    .get(&node.id)
                    .is_some_and(|(for_type, _)| state.defaults.get(for_type) == Some(&node.id)),
            })
            .collect())
    }
    async fn types(&self, _space: &SpaceId) -> Result<Vec<ObjectType>> {
        Err(unused())
    }
    async fn upload_file(&self, space: &SpaceId, name: &str, data: &[u8]) -> Result<ObjectId> {
        let mut state = self.state.lock().unwrap();
        state.next += 1;
        let new = id(&format!("new-{}", state.next));
        state.files.insert(new.clone(), data.to_vec());
        state.nodes.insert(
            new.clone(),
            Node {
                id: new.clone(),
                space: space.clone(),
                name: name.into(),
                type_key: "file".into(),
                refs: Vec::new(),
            },
        );
        Ok(new)
    }
    async fn download_file(&self, _space: &SpaceId, id: &ObjectId) -> Result<Vec<u8>> {
        self.state
            .lock()
            .unwrap()
            .files
            .get(id)
            .cloned()
            .ok_or_else(unused)
    }
    async fn object_markdown(&self, _space: &SpaceId, id: &ObjectId) -> Result<String> {
        self.state
            .lock()
            .unwrap()
            .bodies
            .get(id)
            .cloned()
            .ok_or_else(unused)
    }
    async fn properties(&self, _space: &SpaceId) -> Result<Vec<Property>> {
        // One reference property, so a kept object's link through it is read.
        Ok(vec![Property {
            key: "linked_projects".into(),
            name: String::new(),
            format: "objects".into(),
        }])
    }
    async fn object_archived(&self, _space: &SpaceId, id: &ObjectId) -> Result<bool> {
        Ok(self.state.lock().unwrap().bin.contains(id))
    }
    async fn delete_object(&self, _space: &SpaceId, id: &ObjectId, permanent: bool) -> Result<()> {
        if self.fail_delete_of.as_deref() == Some(id.as_str()) {
            return Err(BackendError::Config("delete refused".into()));
        }
        let mut state = self.state.lock().unwrap();
        // An archive keeps the object in the Bin; a permanent delete removes it.
        if permanent {
            state.nodes.remove(id);
        } else {
            state.bin.insert(id.clone());
        }
        state.deleted.push(id.to_string());
        Ok(())
    }
    async fn object_properties(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
    ) -> Result<BTreeMap<String, PropertyValue>> {
        Ok(self
            .state
            .lock()
            .unwrap()
            .props
            .get(id)
            .cloned()
            .unwrap_or_default())
    }
    async fn object_node(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
        reference_keys: &BTreeSet<String>,
    ) -> Result<Node> {
        if self.fail_read_of.as_deref() == Some(id.as_str()) {
            return Err(BackendError::Config("read refused".into()));
        }
        let state = self.state.lock().unwrap();
        if state.gone.contains(id) {
            return Err(BackendError::Status {
                status: 410,
                message: "deleted for good".into(),
            });
        }
        if state.absent.contains(id) {
            return Err(BackendError::Status {
                status: 404,
                message: "not in this space".into(),
            });
        }
        let mut node = state
            .nodes
            .get(id)
            .cloned()
            .ok_or_else(|| BackendError::Config(format!("no object {id}")))?;
        node.refs = state
            .refs
            .iter()
            .filter(|((owner, key), _)| owner == id && reference_keys.contains(key))
            .flat_map(|(_, ids)| ids.clone())
            .collect();
        if let Some(body) = state.bodies.get(id) {
            node.refs.extend(
                anyherd_core::mention::parse(body)
                    .into_iter()
                    .map(|m| m.object),
            );
        }
        if let Some(targets) = state.links.get(id) {
            node.refs.extend(targets.iter().cloned());
        }
        Ok(node)
    }
    async fn object_body_links(&self, _space: &SpaceId, id: &ObjectId) -> Result<Vec<ObjectId>> {
        let state = self.state.lock().unwrap();
        Ok(state.links.get(id).cloned().unwrap_or_default())
    }
    async fn object_mentions(&self, _space: &SpaceId, id: &ObjectId) -> Result<Vec<Mention>> {
        let state = self.state.lock().unwrap();
        Ok(state
            .bodies
            .get(id)
            .map(|body| anyherd_core::mention::parse(body))
            .unwrap_or_default())
    }
    async fn object_property_refs(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
        keys: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<ObjectId>>> {
        let state = self.state.lock().unwrap();
        Ok(state
            .refs
            .iter()
            .filter(|((owner, key), _)| owner == id && keys.contains(key))
            .map(|((_, key), ids)| (key.clone(), ids.clone()))
            .collect())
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
        space: &SpaceId,
        type_key: &str,
        name: &str,
        markdown: &str,
        properties: &BTreeMap<String, PropertyValue>,
    ) -> Result<ObjectId> {
        if self.fail_create_named.as_deref() == Some(name) {
            return Err(BackendError::Config("create refused".into()));
        }
        let mut state = self.state.lock().unwrap();
        state.next += 1;
        let new = id(&format!("new-{}", state.next));
        state.bodies.insert(new.clone(), markdown.to_owned());
        if self.alter_copies {
            state.props.insert(new.clone(), BTreeMap::new());
        } else {
            state.props.insert(new.clone(), properties.clone());
        }
        state.nodes.insert(
            new.clone(),
            Node {
                id: new.clone(),
                space: space.clone(),
                name: name.into(),
                type_key: type_key.into(),
                refs: Vec::new(),
            },
        );
        state.created.push(name.into());
        Ok(new)
    }
    async fn create_template(
        &self,
        space: &SpaceId,
        template_for: &str,
        name: &str,
        properties: &BTreeMap<String, PropertyValue>,
        blocks: &serde_json::Value,
    ) -> Result<ObjectId> {
        let mut state = self.state.lock().unwrap();
        state.next += 1;
        let new = id(&format!("new-{}", state.next));
        state.bodies.insert(new.clone(), markdown_of_blocks(blocks));
        state.props.insert(new.clone(), properties.clone());
        state
            .template_docs
            .insert(new.clone(), (template_for.into(), blocks.clone()));
        state.nodes.insert(
            new.clone(),
            Node {
                id: new.clone(),
                space: space.clone(),
                name: name.into(),
                type_key: "template".into(),
                refs: Vec::new(),
            },
        );
        state.created.push(name.into());
        Ok(new)
    }
    async fn read_template(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
    ) -> Result<anyherd_backend::TemplateDocument> {
        let (template_for, blocks) = self
            .state
            .lock()
            .unwrap()
            .template_docs
            .get(id)
            .cloned()
            .ok_or_else(unused)?;
        Ok(anyherd_backend::TemplateDocument {
            template_for,
            blocks,
        })
    }
    async fn template_default(&self, _space: &SpaceId, type_key: &str) -> Result<Option<ObjectId>> {
        Ok(self.default_of(type_key))
    }
    async fn set_default_template(
        &self,
        _space: &SpaceId,
        type_key: &str,
        id: &ObjectId,
    ) -> Result<()> {
        self.state
            .lock()
            .unwrap()
            .defaults
            .insert(type_key.to_owned(), id.clone());
        Ok(())
    }
    async fn referrers(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _keys: &BTreeSet<String>,
    ) -> Result<Vec<ObjectSummary>> {
        Err(unused())
    }
    async fn set_references(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
        key: &str,
        ids: &[ObjectId],
    ) -> Result<()> {
        if !self.drop_reference_writes {
            self.state
                .lock()
                .unwrap()
                .refs
                .insert((id.clone(), key.to_owned()), ids.to_vec());
        }
        Ok(())
    }
    async fn object_body_link_styles(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
    ) -> Result<BTreeMap<ObjectId, anyherd_core::body_link::LinkStyle>> {
        let state = self.state.lock().unwrap();
        Ok(state.link_styles.get(id).cloned().unwrap_or_default())
    }
    async fn place_body_link(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
        token: &str,
        target: &ObjectId,
        style: &anyherd_core::body_link::LinkStyle,
    ) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        let placed = state
            .bodies
            .get(id)
            .is_some_and(|body| body.contains(token));
        if !placed {
            return Err(BackendError::MissingBlock(token.to_owned()));
        }
        state
            .links
            .entry(id.clone())
            .or_default()
            .push(target.clone());
        state.placed_styles.push(style.clone());
        Ok(())
    }
    async fn set_emoji_icon(&self, _space: &SpaceId, id: &ObjectId, emoji: &str) -> Result<()> {
        self.state
            .lock()
            .unwrap()
            .icons
            .insert(id.clone(), emoji.to_owned());
        Ok(())
    }
    /// Appends each block's text as a line of the body, as the API reads a paragraph
    /// block back in the markdown. A link block has no text here and adds no line.
    async fn write_blocks(
        &self,
        _space: &SpaceId,
        id: &ObjectId,
        blocks: &[serde_json::Value],
    ) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        let mut lines: Vec<String> = Vec::new();
        for block in blocks {
            if let Some(text) = block.get("text").and_then(serde_json::Value::as_str) {
                lines.push(text.to_owned());
            }
            // A file block reads back as a link to the file, and the file is a link target.
            if block.get("type").and_then(serde_json::Value::as_str) == Some("file") {
                if let Some(target) = block.get("object_id").and_then(serde_json::Value::as_str) {
                    lines.push(format!("[file](http://127.0.0.1:1/file/{target})"));
                    state
                        .links
                        .entry(id.clone())
                        .or_default()
                        .push(ObjectId::new(target));
                }
            }
        }
        state
            .written
            .entry(id.clone())
            .or_default()
            .extend(blocks.iter().cloned());
        let body = state.bodies.entry(id.clone()).or_default();
        if !body.is_empty() && !lines.is_empty() {
            body.push('\n');
        }
        body.push_str(&lines.join("\n"));
        if self.alter_copies {
            body.push_str(" changed");
        }
        Ok(())
    }
}
