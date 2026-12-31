//! Wire types for the v2 read endpoints. Field names come from the v2 spec
//! (`SpaceRow`, `ObjectRow`, `TypeRow`, `ListResponse-*`). Unknown fields are
//! ignored, so the parser does not break when the API adds fields.

use std::collections::BTreeMap;

use anyherd_core::{ObjectId, ObjectSummary, ObjectType, Property, PropertyValue, Space, SpaceId};
use serde::Deserialize;
use serde_json::Value;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod type_definition_tests;
#[cfg(test)]
mod warning_tests;

#[derive(Debug, Deserialize)]
pub struct ListResponse<T> {
    pub data: Vec<T>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Debug, Deserialize)]
pub struct SpaceRow {
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct ObjectRow {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// The type key (`type`) on list and search rows.
    #[serde(default, rename = "type")]
    pub type_key: String,
}

/// The properties a type defines: `type_settings.property_definitions` of its
/// document (`GET .../types/{key}`, confirmed live). The view columns are not used:
/// they include properties the type does not define.
pub fn defined_keys(document: &Value) -> Vec<String> {
    document["type_settings"]["property_definitions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["property"].as_str().map(str::to_owned))
        .collect()
}

/// The key and format of each property a type defines (`type_settings.property_definitions`).
pub fn defined_properties(document: &Value) -> Vec<anyherd_core::schema::PropertyDef> {
    document["type_settings"]["property_definitions"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let key = entry["property"].as_str()?;
            let format = entry["format"].as_str()?;
            let definition = anyherd_core::schema::PropertyDef::new(key, format);
            Some(match entry["section"].as_str() {
                Some(section) => definition.with_section(section),
                None => definition,
            })
        })
        .collect()
}

/// The plural name of a type, from `type_settings.plural_name`. Empty or absent is
/// `None`, which is how the app shows a type with no plural name.
pub fn plural_name_of(document: &Value) -> Option<String> {
    document["type_settings"]["plural_name"]
        .as_str()
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
}

/// The id of a type, from the top-level `id` of its document.
pub fn type_id_of(document: &Value) -> Option<String> {
    document["id"].as_str().map(str::to_owned)
}

/// The emoji of an object's icon, from the top-level `icon` of its read. Only an
/// emoji icon is returned: a named icon, a file or a bare colour is `None`, and a
/// copy does not carry it yet (`docs/API-NOTES.md`, "Object icon, live spike").
pub fn emoji_icon_of(document: &Value) -> Option<String> {
    let icon = &document["icon"];
    if icon["format"].as_str() != Some("emoji") {
        return None;
    }
    icon["emoji"]
        .as_str()
        .filter(|emoji| !emoji.is_empty())
        .map(str::to_owned)
}

/// A row of `GET .../templates`. Templates are not returned by the object list or
/// by search, so the template filter reads this endpoint (`docs/API-NOTES.md`).
#[derive(Debug, Deserialize)]
pub struct TemplateRow {
    pub id: String,
    #[serde(default)]
    pub name: String,
    /// The type key the template is for.
    #[serde(default)]
    pub template_for: String,
    /// True when the template is its type's `default_template`.
    #[serde(default)]
    pub default: bool,
}

#[derive(Debug, Deserialize)]
pub struct TypeRow {
    pub key: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct PropertyRow {
    pub key: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub format: String,
}

/// `GET .../objects/{id}?include=properties`: `properties` maps key to value.
#[derive(Debug, Deserialize)]
pub struct ObjectProperties {
    #[serde(default)]
    pub properties: BTreeMap<String, Value>,
}

/// The `EditResult` of a PATCH. Only the warnings are read.
#[derive(Debug, Deserialize)]
pub struct EditResult {
    #[serde(default)]
    pub warnings: Vec<Value>,
}

impl From<PropertyRow> for Property {
    fn from(row: PropertyRow) -> Self {
        Property {
            key: row.key,
            name: row.name,
            format: row.format,
        }
    }
}

/// Maps a stored JSON value to the TUI's view of it. `null` means not set.
/// Shapes other than text, number and checkbox are kept as their JSON text.
pub fn property_value_from_json(value: &Value) -> Option<PropertyValue> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(PropertyValue::Text(text.clone())),
        Value::Bool(checked) => Some(PropertyValue::Checkbox(*checked)),
        Value::Number(number) => number.as_f64().map(PropertyValue::Number),
        other => Some(PropertyValue::Other(other.to_string())),
    }
}

/// The JSON a write sends for `value`. `Other` has no confirmed write shape.
pub fn property_value_to_json(value: &PropertyValue) -> Option<Value> {
    match value {
        PropertyValue::Text(text) => Some(Value::String(text.clone())),
        PropertyValue::Checkbox(checked) => Some(Value::Bool(*checked)),
        PropertyValue::Number(number) => serde_json::Number::from_f64(*number).map(Value::Number),
        PropertyValue::Other(_) => None,
    }
}

/// A warning as text. The server sends objects with a `message` (and a `hint`);
/// the message is shown. A plain string is used as is, anything else as JSON.
pub fn warning_text(warning: &Value) -> String {
    match warning {
        Value::String(text) => text.clone(),
        Value::Object(map) => match map.get("message").and_then(Value::as_str) {
            Some(message) => message.to_owned(),
            None => warning.to_string(),
        },
        other => other.to_string(),
    }
}

impl From<SpaceRow> for Space {
    fn from(row: SpaceRow) -> Self {
        Space {
            id: SpaceId::new(row.id),
            name: row.name,
        }
    }
}

impl From<TypeRow> for ObjectType {
    fn from(row: TypeRow) -> Self {
        ObjectType {
            key: row.key,
            name: row.name,
        }
    }
}

impl ObjectRow {
    /// The list is already scoped to `space`, so the row does not need to repeat it.
    pub fn into_summary(self, space: &SpaceId) -> ObjectSummary {
        ObjectSummary {
            id: ObjectId::new(self.id),
            space: space.clone(),
            name: self.name,
            type_key: self.type_key,
            template_for: None,
            template_default: false,
        }
    }
}
