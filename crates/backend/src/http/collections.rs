use super::HttpBackend;

use crate::dto::ObjectRow;
use crate::error::{BackendError, Result};
use crate::QueryDefinition;
use anyherd_core::{ObjectId, SpaceId};
use serde_json::{json, Value};
impl HttpBackend {
    pub(super) async fn collection_items(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<Vec<ObjectId>> {
        let rows: Vec<ObjectRow> = self
            .get_json_list(&format!("/v2/spaces/{space}/collections/{id}/objects"))
            .await?;
        Ok(rows.into_iter().map(|row| ObjectId::new(row.id)).collect())
    }

    pub(super) async fn create_collection(
        &self,
        space: &SpaceId,
        name: &str,
        items: &[ObjectId],
    ) -> Result<ObjectId> {
        const MAX_ITEMS: usize = 1000;
        if items.len() > MAX_ITEMS {
            return Err(BackendError::Config(format!(
                "a collection holds at most {MAX_ITEMS} items, got {}",
                items.len()
            )));
        }
        let list: Vec<&str> = items.iter().map(ObjectId::as_str).collect();
        let body = json!({ "name": name, "items": list });
        let created: Value = self
            .post_json(&format!("/v2/spaces/{space}/collections"), &body)
            .await?;
        created
            .get("id")
            .and_then(Value::as_str)
            .map(ObjectId::new)
            .ok_or_else(|| BackendError::Config("the create response has no collection id".into()))
    }

    /// The type a query lists (`query_source.types`, read from the object) and the
    /// filters of its first view (`GET .../queries/{id}/views`). `docs/API-NOTES.md`,
    /// "Query spike, live".
    pub(super) async fn query_definition(
        &self,
        space: &SpaceId,
        id: &ObjectId,
    ) -> Result<QueryDefinition> {
        let object: Value = self
            .get_json(&format!(
                "/v2/spaces/{space}/objects/{id}?include=properties"
            ))
            .await?;
        let type_key = object
            .pointer("/query_source/types/0")
            .and_then(Value::as_str)
            .ok_or_else(|| BackendError::Config(format!("query {id} lists no type")))?
            .to_owned();
        let views: Value = self
            .get_json(&format!("/v2/spaces/{space}/queries/{id}/views"))
            .await?;
        let filters = views
            .pointer("/data/0/filters")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(QueryDefinition { type_key, filters })
    }

    /// `POST .../queries` with the name, the type key and the filters.
    pub(super) async fn create_query(
        &self,
        space: &SpaceId,
        name: &str,
        type_key: &str,
        filters: &[Value],
    ) -> Result<ObjectId> {
        let body = json!({ "name": name, "type": type_key, "filters": filters });
        let created: Value = self
            .post_json(&format!("/v2/spaces/{space}/queries"), &body)
            .await?;
        created
            .get("id")
            .and_then(Value::as_str)
            .map(ObjectId::new)
            .ok_or_else(|| BackendError::Config("the create response has no query id".into()))
    }
}
