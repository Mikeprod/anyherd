//! Backend trait and the HTTP implementation for the local Anytype API.
//!
//! M1 covers read calls only. `object_markdown` returns the read-only Markdown
//! rendering the API provides (`?format=md`), so the TUI never parses blocks.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;

use anyherd_core::access::KeyAccess;
use anyherd_core::plan::Node;
use anyherd_core::schema::PropertyDef;
use anyherd_core::{ObjectId, ObjectSummary, ObjectType, Property, PropertyValue, Space, SpaceId};

mod auth;
mod dto;

/// A template as the API holds it: the type it is for, and its document's blocks.
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateDocument {
    pub template_for: String,
    pub blocks: serde_json::Value,
}

/// One page of an object list. `next` is the offset to ask for next, or `None`
/// when the list is complete.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectPage {
    pub items: Vec<ObjectSummary>,
    pub next: Option<usize>,
}

impl ObjectPage {
    /// A complete list as one page.
    #[must_use]
    pub fn whole(items: Vec<ObjectSummary>) -> Self {
        Self { items, next: None }
    }
}
mod error;
mod http;
mod links;

pub use links::{file_block_targets, is_file_block};
mod pairing;
#[cfg(test)]
mod test_server;

pub use auth::ApiKey;
pub use error::{BackendError, Result};
pub use http::HttpBackend;
pub use pairing::{Grant, Paired, Pairing};
mod query;
mod schema_steps;
#[cfg(test)]
mod tests;

pub use query::QueryDefinition;
pub use schema_steps::apply_schema_steps;
pub use schema_steps::plan_type_creation;

pub trait Backend: Send + Sync {
    fn spaces(&self) -> impl Future<Output = Result<Vec<Space>>> + Send;
    /// What the key may do in each space. A backend that cannot say answers unknown.
    fn key_access(&self) -> impl Future<Output = Result<KeyAccess>> + Send {
        async { Ok(KeyAccess::default()) }
    }
    /// The user's own role in `space`, in the API's word, when the space has more than
    /// one member. `None` for a space that is not shared.
    fn shared_role(&self, _space: &SpaceId) -> impl Future<Output = Result<Option<String>>> + Send {
        async { Ok(None) }
    }
    /// Lists the objects of a space, or only those of `type_key` when given.
    fn objects(
        &self,
        space: &SpaceId,
        type_key: Option<&str>,
    ) -> impl Future<Output = Result<Vec<ObjectSummary>>> + Send;
    /// One page of the object list starting at `offset`, for the list view. The
    /// first page is asked with offset 0; a later one with the `next` of the page
    /// before. A backend without paging returns the whole list at offset 0.
    fn objects_page(
        &self,
        space: &SpaceId,
        type_key: Option<&str>,
        offset: usize,
    ) -> impl Future<Output = Result<ObjectPage>> + Send {
        async move {
            if offset == 0 {
                Ok(ObjectPage::whole(self.objects(space, type_key).await?))
            } else {
                Ok(ObjectPage::whole(Vec::new()))
            }
        }
    }
    /// Lists the Bin of a space: its archived objects (`docs/API-NOTES.md`, "Bin").
    fn archived_objects(
        &self,
        space: &SpaceId,
    ) -> impl Future<Output = Result<Vec<ObjectSummary>>> + Send;
    fn types(&self, space: &SpaceId) -> impl Future<Output = Result<Vec<ObjectType>>> + Send;
    fn object_markdown(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> impl Future<Output = Result<String>> + Send;
    /// The property definitions of a space: key, display name and format.
    fn properties(&self, space: &SpaceId) -> impl Future<Output = Result<Vec<Property>>> + Send;
    /// The values set on one object, by property key. Unset properties are absent.
    fn object_properties(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> impl Future<Output = Result<BTreeMap<String, PropertyValue>>> + Send;
    /// One object as the move planner needs it: its type and its outgoing
    /// references, from the `reference_keys` properties and the `link` blocks.
    fn object_node(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        reference_keys: &BTreeSet<String>,
    ) -> impl Future<Output = Result<Node>> + Send;
    /// Whether the object is in its space's Bin. The default says no, for backends
    /// that do not keep a Bin.
    fn object_archived(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<bool>> + Send {
        async { Ok(false) }
    }
    /// Deletes an object. Without `permanent` it goes to the space's Bin, where it
    /// can be restored; with it, the object is removed for good (`docs/API-NOTES.md`,
    /// "Bin"). A backend that cannot delete says so.
    fn delete_object(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _permanent: bool,
    ) -> impl Future<Output = Result<()>> + Send {
        async {
            Err(BackendError::Config(
                "this backend cannot delete objects".into(),
            ))
        }
    }
    /// A template's type and document blocks, read with full block ids
    /// (`GET .../objects/{id}?include=properties,blocks&ids=full`, `docs/API-NOTES.md`,
    /// "Template copy, live").
    fn read_template(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<TemplateDocument>> + Send {
        async {
            Err(BackendError::Config(
                "this backend cannot read templates".into(),
            ))
        }
    }
    /// The id of the type's default template in `space`, if it has one.
    fn template_default(
        &self,
        _space: &SpaceId,
        _type_key: &str,
    ) -> impl Future<Output = Result<Option<ObjectId>>> + Send {
        async {
            Err(BackendError::Config(
                "this backend cannot read template defaults".into(),
            ))
        }
    }
    /// Creates a template for `template_for` with the given name, values and blocks
    /// (`POST .../templates`, `docs/API-NOTES.md`, "Template copy, live").
    fn create_template(
        &self,
        _space: &SpaceId,
        _template_for: &str,
        _name: &str,
        _properties: &BTreeMap<String, PropertyValue>,
        _blocks: &serde_json::Value,
    ) -> impl Future<Output = Result<ObjectId>> + Send {
        async {
            Err(BackendError::Config(
                "this backend cannot create templates".into(),
            ))
        }
    }
    /// Makes `id` the default template of `type_key` (`PATCH .../types/{key}`
    /// with `default_template`, `docs/API-NOTES.md`, "Default template, live").
    fn set_default_template(
        &self,
        _space: &SpaceId,
        _type_key: &str,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<()>> + Send {
        async {
            Err(BackendError::Config(
                "this backend cannot set a default template".into(),
            ))
        }
    }
    /// Restores an archived object from its space's Bin (`POST .../objects/{id}/restore`,
    /// `docs/API-NOTES.md`, "Bin"). A backend without a Bin says so.
    fn restore_object(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<()>> + Send {
        async {
            Err(BackendError::Config(
                "this backend cannot restore objects".into(),
            ))
        }
    }
    /// The ids in each of `keys` properties of one object, by key. Body links and
    /// mentions are not included: `object_node` adds them to every read.
    fn object_property_refs(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        keys: &BTreeSet<String>,
    ) -> impl Future<Output = Result<BTreeMap<String, Vec<ObjectId>>>> + Send;
    /// The mentions in the body of one object, in block order. Their targets are
    /// also in `object_node`'s refs. `docs/API-NOTES.md`, "Mentions, live".
    fn object_mentions(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> impl Future<Output = Result<Vec<anyherd_core::mention::Mention>>> + Send;
    /// The distinct targets of the body `link` blocks of one object, in block order.
    /// Unlike `object_node`'s refs, a target that is also a mention is listed here, so a
    /// body link and a mention to the same object are both seen. `docs/API-NOTES.md`,
    /// "Links, live".
    fn object_body_links(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> impl Future<Output = Result<Vec<ObjectId>>> + Send;
    /// The body of one object in document order: the text of each block that has some,
    /// and the target of each `link` block. The order is what the preview needs to place a
    /// link block the markdown read leaves out. Empty by default; the HTTP backend reads it
    /// from the same read as `object_body_links` (`docs/API-NOTES.md`, "Read order, live").
    fn object_body_blocks(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<Vec<anyherd_core::body_link::Block>>> + Send {
        async { Ok(Vec::new()) }
    }
    /// The objects of `space` that hold `id` in one of the `keys` properties: the
    /// objects that link to it. A read does not return backlinks, so this is a
    /// search (`docs/API-NOTES.md`, "Backlinks by search, live").
    fn referrers(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        keys: &BTreeSet<String>,
    ) -> impl Future<Output = Result<Vec<ObjectSummary>>> + Send;
    /// The properties a type defines, with their formats. Read-only, for the move check.
    fn type_property_defs(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> impl Future<Output = Result<Vec<anyherd_core::schema::PropertyDef>>> + Send;
    /// The property keys a type defines, in the order of its document.
    fn type_property_keys(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> impl Future<Output = Result<Vec<String>>> + Send;
    /// Sets one property on one object. Returns the server's warnings, which
    /// it gives for example when the property is not on the object's type.
    fn set_property(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        key: &str,
        value: &PropertyValue,
    ) -> impl Future<Output = Result<Vec<String>>> + Send;
    /// Creates a property in the space, with an explicit key so a name the space
    /// already uses is not refused (`docs/API-NOTES.md`). Step 0 of a move.
    fn create_property(
        &self,
        space: &SpaceId,
        key: &str,
        format: &str,
    ) -> impl Future<Output = Result<()>> + Send;
    /// Creates a type with `properties`, each with its section. They must exist in the space.
    /// `plural_name` is sent when there is one.
    fn create_type(
        &self,
        space: &SpaceId,
        key: &str,
        name: &str,
        properties: &[PropertyDef],
        plural_name: Option<&str>,
    ) -> impl Future<Output = Result<()>> + Send;
    /// The type's plural name, if it has one.
    fn type_plural_name(
        &self,
        space: &SpaceId,
        type_key: &str,
    ) -> impl Future<Output = Result<Option<String>>> + Send;
    /// The id of a type, from its document. The default says none, for backends that
    /// do not give types an id.
    fn type_id(
        &self,
        _space: &SpaceId,
        _type_key: &str,
    ) -> impl Future<Output = Result<Option<String>>> + Send {
        async { Ok(None) }
    }
    /// Adds a property to a type that exists, with its section if it has one. An
    /// unknown property is created by the API.
    fn add_type_property(
        &self,
        space: &SpaceId,
        type_key: &str,
        key: &str,
        format: &str,
        section: Option<&str>,
    ) -> impl Future<Output = Result<()>> + Send;
    /// Creates an object with a name, a markdown body and scalar property values.
    /// The template is `none`, so the type's default content is not added. This is
    /// the copy route: there is no copy endpoint, and the id always changes
    /// (`docs/API-NOTES.md`, "Copy ids, live spike"). Returns the new id.
    fn create_object(
        &self,
        space: &SpaceId,
        type_key: &str,
        name: &str,
        markdown: &str,
        properties: &BTreeMap<String, PropertyValue>,
    ) -> impl Future<Output = Result<ObjectId>> + Send;
    /// The emoji of an object's icon, or `None` when it has no emoji icon. A backend that
    /// does not read icons answers `None`.
    fn object_emoji_icon(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<Option<String>>> + Send {
        async { Ok(None) }
    }
    /// Sets the object's icon to `emoji`. A backend that cannot write icons refuses.
    fn set_emoji_icon(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        emoji: &str,
    ) -> impl Future<Output = Result<()>> + Send {
        let _ = (space, id, emoji);
        async {
            Err(BackendError::Config(
                "setting an icon is not supported by this backend".into(),
            ))
        }
    }
    /// The blocks of one object in document order, each as the API reads it minus its
    /// `id` and `children`, so `write_blocks` can put it back. Empty by default.
    fn object_blocks(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<Vec<serde_json::Value>>> + Send {
        async { Ok(Vec::new()) }
    }
    /// Appends `blocks` to the end of the body of `id`, in order, as blocks and not as
    /// markdown: a single newline in markdown does not start a block, so a copy written
    /// that way merges lines (`docs/API-NOTES.md`, "Block copy, live"). Each edit takes at
    /// most 256 blocks. A backend that cannot write blocks refuses.
    fn write_blocks(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        blocks: &[serde_json::Value],
    ) -> impl Future<Output = Result<()>> + Send {
        let _ = (space, id, blocks);
        async {
            Err(BackendError::Config(
                "writing blocks is not supported by this backend".into(),
            ))
        }
    }
    /// The card style and icon size of each `link` block of one object, by target. A
    /// backend that does not keep them answers empty. `docs/API-NOTES.md`, "Link block
    /// style, live".
    fn object_body_link_styles(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> impl Future<Output = Result<BTreeMap<ObjectId, anyherd_core::body_link::LinkStyle>>> + Send
    {
        let _ = (space, id);
        async { Ok(BTreeMap::new()) }
    }
    /// Puts a `link` block to `target` in `id`, where the paragraph `token` is, and
    /// removes the paragraph. Nothing is written when the link is already there. The
    /// block takes `style`, as the source's link block had it. Both objects must be in
    /// `space`: a link across spaces is refused (`docs/API-NOTES.md`, "Cross-space, live").
    fn place_body_link(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        token: &str,
        target: &ObjectId,
        style: &anyherd_core::body_link::LinkStyle,
    ) -> impl Future<Output = Result<()>> + Send;
    /// Sets an `objects`-format property to a list of object ids in the same space.
    fn set_references(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        key: &str,
        ids: &[ObjectId],
    ) -> impl Future<Output = Result<()>> + Send;
    /// The member ids of a collection, in its stored order (`GET .../collections/{id}/objects`).
    /// The default is for backends that have no collections.
    fn collection_items(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<Vec<ObjectId>>> + Send {
        async {
            Err(BackendError::Config(
                "collections are not read by this backend".into(),
            ))
        }
    }
    /// Creates a collection named `name` holding `items`, all in `space`. The API
    /// refuses an item id that does not resolve in the space (`docs/API-NOTES.md`).
    fn create_collection(
        &self,
        _space: &SpaceId,
        _name: &str,
        _items: &[ObjectId],
    ) -> impl Future<Output = Result<ObjectId>> + Send {
        async {
            Err(BackendError::Config(
                "collections are not created by this backend".into(),
            ))
        }
    }
    /// The bytes of a file object (`GET .../files/{id}/content`).
    fn download_file(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<Vec<u8>>> + Send {
        async {
            Err(BackendError::Config(
                "files are not downloaded by this backend".into(),
            ))
        }
    }
    /// Uploads bytes as a new file in `space` (`POST .../files`). Returns the new id.
    fn upload_file(
        &self,
        _space: &SpaceId,
        _name: &str,
        _data: &[u8],
    ) -> impl Future<Output = Result<ObjectId>> + Send {
        async {
            Err(BackendError::Config(
                "files are not uploaded by this backend".into(),
            ))
        }
    }
    /// A query's stored definition: the type it lists and its first view's filters.
    /// The default is for backends that have no queries.
    fn query_definition(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> impl Future<Output = Result<QueryDefinition>> + Send {
        async {
            Err(BackendError::Config(
                "queries are not read by this backend".into(),
            ))
        }
    }
    /// Creates a query named `name` that lists `type_key` objects matching `filters`
    /// (the stored filter shape of `docs/API-NOTES.md`). Returns the new id.
    fn create_query(
        &self,
        _space: &SpaceId,
        _name: &str,
        _type_key: &str,
        _filters: &[serde_json::Value],
    ) -> impl Future<Output = Result<ObjectId>> + Send {
        async {
            Err(BackendError::Config(
                "queries are not created by this backend".into(),
            ))
        }
    }
}
