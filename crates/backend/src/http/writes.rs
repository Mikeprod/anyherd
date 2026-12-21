use super::{Access, HttpBackend};

use super::transport::{read_bytes, status_message};
use crate::dto::{property_value_to_json, warning_text, EditResult};
use crate::error::{BackendError, Result};
use anyterm_core::schema::PropertyDef;
use anyterm_core::{ObjectId, PropertyValue, SpaceId};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// The most blocks one `insert_blocks` op takes (`GET /v2/schemas/ops/insert_blocks`).
const MAX_BLOCKS_PER_INSERT: usize = 256;

/// The error for a 403 on a delete. `not_created_by_this_key` names an object the
/// key did not create (`docs/API-NOTES.md`, "Bin"); any other 403 keeps the usual text.
fn forbidden_delete(body: &[u8]) -> BackendError {
    let code = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| value.get("code")?.as_str().map(str::to_owned));
    if code.as_deref() == Some("not_created_by_this_key") {
        return BackendError::NotCreatedByKey;
    }
    BackendError::Status {
        status: 403,
        message: status_message(403, body),
    }
}

impl HttpBackend {
    /// `DELETE` on an object: into the Bin, or for good with `permanent`
    /// (`docs/API-NOTES.md`, "Bin").
    pub(super) async fn delete_object(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        permanent: bool,
    ) -> Result<()> {
        let query = if permanent { "?permanent=true" } else { "" };
        let path = format!("/v2/spaces/{space}/objects/{id}{query}");
        tracing::debug!(path, "DELETE");
        let response = self
            .send(Access::Write, || self.client.delete(self.url(&path)))
            .await?;
        if response.status() == reqwest::StatusCode::FORBIDDEN {
            let body = response.bytes().await?;
            return Err(forbidden_delete(&body));
        }
        read_bytes(response).await.map(|_| ())
    }

    /// `POST .../objects/{id}/restore` with an empty body (`docs/API-NOTES.md`, "Bin").
    pub(super) async fn restore_object(&self, space: &SpaceId, id: &ObjectId) -> Result<()> {
        let _: Value = self
            .post_json(
                &format!("/v2/spaces/{space}/objects/{id}/restore"),
                &json!({}),
            )
            .await?;
        Ok(())
    }

    pub(super) async fn set_property(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        key: &str,
        value: &PropertyValue,
    ) -> Result<Vec<String>> {
        let json_value = property_value_to_json(value).ok_or_else(|| {
            BackendError::Config(format!("the value of {key} has no confirmed write shape"))
        })?;
        let mut set = serde_json::Map::new();
        set.insert(key.to_owned(), json_value);
        // The PATCH body is an op list (`set_properties`, confirmed in API-NOTES W5).
        let body = json!({ "ops": [{ "op": "set_properties", "set": set }] });
        let edit: EditResult = self
            .patch_json(&format!("/v2/spaces/{space}/objects/{id}"), &body)
            .await?;
        Ok(edit.warnings.iter().map(warning_text).collect())
    }

    /// Sets an emoji icon with the `icon_emoji` property through `set_properties`. The
    /// confirmed route: the read then shows `{"format": "emoji", "emoji": ...}`.
    pub(super) async fn set_emoji_icon(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        emoji: &str,
    ) -> Result<()> {
        let body = json!({ "ops": [{ "op": "set_properties", "set": { "icon_emoji": emoji } }] });
        let _: Value = self
            .patch_json(&format!("/v2/spaces/{space}/objects/{id}"), &body)
            .await?;
        Ok(())
    }

    pub(super) async fn create_property(
        &self,
        space: &SpaceId,
        key: &str,
        format: &str,
    ) -> Result<()> {
        // `key` is explicit, so the API does not refuse a name another property uses.
        let body = json!({ "name": key, "key": key, "format": format });
        let _: Value = self
            .post_json(&format!("/v2/spaces/{space}/properties"), &body)
            .await?;
        Ok(())
    }

    pub(super) async fn create_type(
        &self,
        space: &SpaceId,
        key: &str,
        name: &str,
        properties: &[PropertyDef],
        plural_name: Option<&str>,
    ) -> Result<()> {
        // The flat body; `api_key` names the type (`docs/API-NOTES.md`). A section is
        // sent only when the source has one.
        let definitions: Vec<Value> = properties
            .iter()
            .map(|property| {
                let mut definition = json!({ "property": property.key });
                if let Some(section) = &property.section {
                    definition["section"] = json!(section);
                }
                definition
            })
            .collect();
        let mut body = json!({ "name": name, "api_key": key, "property_definitions": definitions });
        if let Some(plural) = plural_name {
            body["plural_name"] = json!(plural);
        }
        let _: Value = self
            .post_json(&format!("/v2/spaces/{space}/types"), &body)
            .await?;
        Ok(())
    }

    pub(super) async fn add_type_property(
        &self,
        space: &SpaceId,
        type_key: &str,
        key: &str,
        format: &str,
        section: Option<&str>,
    ) -> Result<()> {
        let mut op = json!({ "op": "add_property", "property": key, "format": format });
        if let Some(section) = section {
            op["section"] = json!(section);
        }
        let body = json!({ "ops": [op] });
        let _: Value = self
            .patch_json(&format!("/v2/spaces/{space}/types/{type_key}"), &body)
            .await?;
        Ok(())
    }

    /// `POST .../templates` with the template's document: `template_for`, its
    /// values and its blocks as read with full ids (`docs/API-NOTES.md`,
    /// "Template copy, live").
    pub(super) async fn create_template(
        &self,
        space: &SpaceId,
        template_for: &str,
        name: &str,
        properties: &BTreeMap<String, PropertyValue>,
        blocks: &Value,
    ) -> Result<ObjectId> {
        let mut set = serde_json::Map::new();
        set.insert("name".into(), json!(name));
        for (key, value) in properties {
            let json_value = property_value_to_json(value).ok_or_else(|| {
                BackendError::Config(format!("the value of {key} has no confirmed write shape"))
            })?;
            set.insert(key.clone(), json_value);
        }
        let body = json!({
            "formatVersion": "2.0",
            "kind": "template",
            "template_for": template_for,
            "properties": set,
            "blocks": blocks,
        });
        let created: Value = self
            .post_json(&format!("/v2/spaces/{space}/templates"), &body)
            .await?;
        created
            .get("id")
            .and_then(Value::as_str)
            .map(ObjectId::new)
            .ok_or_else(|| BackendError::Config("the create response has no template id".into()))
    }

    /// `PATCH .../types/{key}` with `default_template` (`docs/API-NOTES.md`,
    /// "Default template, live"). Only one template is the default at a time.
    pub(super) async fn set_default_template(
        &self,
        space: &SpaceId,
        type_key: &str,
        id: &ObjectId,
    ) -> Result<()> {
        let body = json!({ "default_template": id.as_str() });
        let _: Value = self
            .patch_json(&format!("/v2/spaces/{space}/types/{type_key}"), &body)
            .await?;
        Ok(())
    }

    pub(super) async fn create_object(
        &self,
        space: &SpaceId,
        type_key: &str,
        name: &str,
        markdown: &str,
        properties: &BTreeMap<String, PropertyValue>,
    ) -> Result<ObjectId> {
        let mut set = serde_json::Map::new();
        for (key, value) in properties {
            let json_value = property_value_to_json(value).ok_or_else(|| {
                BackendError::Config(format!("the value of {key} has no confirmed write shape"))
            })?;
            set.insert(key.clone(), json_value);
        }
        // Shortcut form (`docs/API-NOTES.md`). `template: none` keeps the type's
        // default content out of the copy.
        let mut body =
            json!({ "type": type_key, "name": name, "template": "none", "properties": set });
        if !markdown.is_empty() {
            body["markdown"] = json!(markdown);
        }
        let created: Value = self
            .post_json(&format!("/v2/spaces/{space}/objects"), &body)
            .await?;
        created
            .get("id")
            .and_then(Value::as_str)
            .map(ObjectId::new)
            .ok_or_else(|| BackendError::Config("the create response has no object id".into()))
    }

    pub(super) async fn place_body_link(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        token: &str,
        target: &ObjectId,
        style: &anyterm_core::body_link::LinkStyle,
    ) -> Result<()> {
        let document: Value = self
            .get_json(&format!("/v2/spaces/{space}/objects/{id}?include=blocks"))
            .await?;
        let blocks = document
            .get("blocks")
            .and_then(Value::as_array)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let placeholder = blocks
            .iter()
            .find(|block| {
                block["type"] == "paragraph" && block["text"].as_str().map(str::trim) == Some(token)
            })
            .and_then(|block| block["id"].as_str());
        let Some(placeholder) = placeholder else {
            // A rerun finds the link already placed; anything else is a copy without its token.
            if blocks.iter().any(|block| {
                block["type"] == "link" && block["object_id"].as_str() == Some(target.as_str())
            }) {
                return Ok(());
            }
            return Err(BackendError::MissingBlock(token.to_owned()));
        };
        // The link goes before the token, and the token is deleted, in one edit. The style
        // the source's link block had goes with it; a field the source did not set is left out.
        let mut block = json!({ "type": "link", "object_id": target.as_str() });
        if let Some(card) = &style.card_style {
            block["card_style"] = json!(card);
        }
        if let Some(icon) = &style.icon_size {
            block["icon_size"] = json!(icon);
        }
        let body = json!({
            "ops": [
                { "op": "insert_blocks", "before": placeholder, "blocks": [block] },
                { "op": "delete_block", "id": placeholder }
            ]
        });
        let _: EditResult = self
            .patch_json(&format!("/v2/spaces/{space}/objects/{id}"), &body)
            .await?;
        Ok(())
    }

    /// Appends `blocks` in order, one `insert_blocks` op per edit. The schema takes at most
    /// 256 blocks in one insert (`GET /v2/schemas/ops/insert_blocks`).
    pub(super) async fn write_blocks(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        blocks: &[Value],
    ) -> Result<()> {
        for chunk in blocks.chunks(MAX_BLOCKS_PER_INSERT) {
            let body = json!({ "ops": [{ "op": "insert_blocks", "blocks": chunk }] });
            let _: EditResult = self
                .patch_json(&format!("/v2/spaces/{space}/objects/{id}"), &body)
                .await?;
        }
        Ok(())
    }

    pub(super) async fn set_references(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        key: &str,
        ids: &[ObjectId],
    ) -> Result<()> {
        let list: Vec<&str> = ids.iter().map(ObjectId::as_str).collect();
        let mut set = serde_json::Map::new();
        set.insert(key.to_owned(), json!(list));
        let body = json!({ "ops": [{ "op": "set_properties", "set": set }] });
        let _: EditResult = self
            .patch_json(&format!("/v2/spaces/{space}/objects/{id}"), &body)
            .await?;
        Ok(())
    }
}
