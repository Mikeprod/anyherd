use super::{next_offset, template_summary, HttpBackend, ListResponse, TemplateRow};

use crate::dto::{ObjectRow, PropertyRow, SpaceRow, TypeRow};
use crate::error::Result;
use crate::ObjectPage;
use anyterm_core::{ObjectId, ObjectSummary, ObjectType, Property, Space, SpaceId};
use serde_json::{json, Value};
use std::collections::BTreeSet;
impl HttpBackend {
    pub(super) async fn spaces(&self) -> Result<Vec<Space>> {
        let rows: Vec<SpaceRow> = self.get_json_list("/v2/spaces").await?;
        Ok(rows.into_iter().map(Space::from).collect())
    }

    pub(super) async fn objects(
        &self,
        space: &SpaceId,
        type_key: Option<&str>,
    ) -> Result<Vec<ObjectSummary>> {
        if type_key == Some("template") {
            return self.templates(space).await;
        }
        let rows: Vec<ObjectRow> = match type_key {
            None => {
                let mut rows: Vec<ObjectRow> = self
                    .get_json_list(&format!("/v2/spaces/{space}/objects"))
                    .await?;
                self.add_unlisted(space, &mut rows).await?;
                rows
            }
            // Type filtering goes through the space search, whose body has a `type`
            // field (`docs/API-NOTES.md`). Confirmed on a live instance: an empty query
            // returns every object of the type, and the type key is the right value.
            Some(key) => {
                let body = json!({ "query": "", "type": key });
                self.paged_all(&format!("/v2/spaces/{space}/search"), Some(&body))
                    .await?
            }
        };
        Ok(rows
            .into_iter()
            .map(|row| row.into_summary(space))
            .collect())
    }

    /// One page of the object list (see `Backend::objects_page`). The unlisted types
    /// (`UNLISTED_TYPES`) are added to the last page only: they are never in the
    /// object list, so they cannot repeat an object from an earlier page.
    pub(super) async fn objects_page(
        &self,
        space: &SpaceId,
        type_key: Option<&str>,
        offset: usize,
    ) -> Result<ObjectPage> {
        if type_key == Some("template") {
            let page: ListResponse<TemplateRow> = self
                .one_page(&format!("/v2/spaces/{space}/templates"), None, offset)
                .await?;
            let next = next_offset(offset, page.data.len(), page.has_more);
            let items = page
                .data
                .into_iter()
                .map(|row| template_summary(space, row))
                .collect();
            return Ok(ObjectPage { items, next });
        }
        let (rows, next) = match type_key {
            None => {
                let page: ListResponse<ObjectRow> = self
                    .one_page(&format!("/v2/spaces/{space}/objects"), None, offset)
                    .await?;
                let next = next_offset(offset, page.data.len(), page.has_more);
                let mut rows = page.data;
                if next.is_none() {
                    self.add_unlisted(space, &mut rows).await?;
                }
                (rows, next)
            }
            Some(key) => {
                let body = json!({ "query": "", "type": key });
                let page: ListResponse<ObjectRow> = self
                    .one_page(&format!("/v2/spaces/{space}/search"), Some(&body), offset)
                    .await?;
                let next = next_offset(offset, page.data.len(), page.has_more);
                (page.data, next)
            }
        };
        let items = rows
            .into_iter()
            .map(|row| row.into_summary(space))
            .collect();
        Ok(ObjectPage { items, next })
    }

    pub(super) async fn archived_objects(&self, space: &SpaceId) -> Result<Vec<ObjectSummary>> {
        // The Bin is a space search with `is_archived=true` (`docs/API-NOTES.md`, "Bin").
        let body = json!({ "filter": "is_archived=true" });
        let rows: Vec<ObjectRow> = self
            .paged_all(&format!("/v2/spaces/{space}/search"), Some(&body))
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| row.into_summary(space))
            .collect())
    }

    pub(super) async fn referrers(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        keys: &BTreeSet<String>,
    ) -> Result<Vec<ObjectSummary>> {
        if keys.is_empty() {
            return Ok(Vec::new());
        }
        // One search, an `or` over the reference properties, each a `contains` on the id.
        // The value is a quoted string (`docs/API-NOTES.md`, "Backlinks by search, live").
        let terms: Vec<Value> = keys
            .iter()
            .map(|key| json!({ "property": key, "condition": "contains", "value": id.as_str() }))
            .collect();
        let body = json!({ "filters": [{ "operator": "or", "filters": terms }] });
        let rows: Vec<ObjectRow> = self
            .paged_all(&format!("/v2/spaces/{space}/search"), Some(&body))
            .await?;
        Ok(rows
            .into_iter()
            .map(|row| row.into_summary(space))
            .filter(|object| object.id != *id)
            .collect())
    }

    pub(super) async fn types(&self, space: &SpaceId) -> Result<Vec<ObjectType>> {
        let rows: Vec<TypeRow> = self
            .get_json_list(&format!("/v2/spaces/{space}/types"))
            .await?;
        Ok(rows.into_iter().map(ObjectType::from).collect())
    }

    pub(super) async fn properties(&self, space: &SpaceId) -> Result<Vec<Property>> {
        let rows: Vec<PropertyRow> = self
            .get_json_list(&format!("/v2/spaces/{space}/properties"))
            .await?;
        Ok(rows.into_iter().map(Property::from).collect())
    }
}
