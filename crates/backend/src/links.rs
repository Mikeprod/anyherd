//! Outgoing references of one object, for the move planner (DESIGN.md section 3).
//!
//! Confirmed live in the scratch space (`docs/API-NOTES.md`, "Links, live"):
//! - an object reference is an ID inside a property, as a string or an array
//!   of strings (`linked_projects`);
//! - a body link is a block of type `link` with an `object_id`.
//!
//! Pure: the caller fetches the document, and this module only reads it.

use std::collections::{BTreeMap, BTreeSet};

use anyterm_core::body_link::{Block, LinkStyle};
use anyterm_core::mention::Mention;
use anyterm_core::plan::Node;
use anyterm_core::{ObjectId, SpaceId};
use serde_json::Value;

/// Builds the planner's node from `GET .../objects/{id}?include=properties,blocks`.
///
/// `reference_keys` are the property keys that hold outgoing references (see
/// `anyterm_core::props::reference_keys`). Other properties are ignored, even
/// when their value looks like an ID.
pub(crate) fn node_from_read(
    space: &SpaceId,
    id: &ObjectId,
    document: &Value,
    reference_keys: &BTreeSet<String>,
) -> Node {
    let type_key = document
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    let mut refs = property_refs(document, reference_keys);
    refs.extend(body_refs(document));
    let empty = Vec::new();
    let blocks = document
        .get("blocks")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    // An object's own file block is its content, not a dependency: a file object's
    // body holds one that points at the file itself.
    refs.extend(
        file_block_targets(blocks)
            .into_iter()
            .filter(|target| target != id),
    );
    refs.extend(mentions_from_read(document).into_iter().map(|m| m.object));
    Node {
        id: id.clone(),
        space: space.clone(),
        name: name_of(document),
        type_key,
        refs: first_occurrences(refs),
    }
}

/// The `name` system property, or empty when the read has none.
fn name_of(document: &Value) -> String {
    document
        .get("properties")
        .and_then(|properties| properties.get("name"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// The ids in each of `keys` properties, by key. Keys the object lacks are absent.
pub(crate) fn property_refs_by_key(
    document: &Value,
    keys: &BTreeSet<String>,
) -> std::collections::BTreeMap<String, Vec<ObjectId>> {
    let Some(properties) = document.get("properties").and_then(Value::as_object) else {
        return Default::default();
    };
    properties
        .iter()
        .filter(|(key, _)| keys.contains(key.as_str()))
        .map(|(key, value)| (key.clone(), ids_in(value)))
        .collect()
}

fn property_refs(document: &Value, reference_keys: &BTreeSet<String>) -> Vec<ObjectId> {
    let Some(properties) = document.get("properties").and_then(Value::as_object) else {
        return Vec::new();
    };
    properties
        .iter()
        .filter(|(key, _)| reference_keys.contains(key.as_str()))
        .flat_map(|(_, value)| ids_in(value))
        .collect()
}

/// The mentions in the text of every block, in block order (`anyterm_core::mention`).
pub(crate) fn mentions_from_read(document: &Value) -> Vec<Mention> {
    let Some(blocks) = document.get("blocks").and_then(Value::as_array) else {
        return Vec::new();
    };
    blocks
        .iter()
        .filter_map(|block| block.get("text").and_then(Value::as_str))
        .flat_map(anyterm_core::mention::parse)
        .collect()
}

/// The distinct targets of the body `link` blocks, in block order. A target that is
/// also a mention is listed here too: `object_node` and mentions do not tell them apart.
pub(crate) fn body_links_from_read(document: &Value) -> Vec<ObjectId> {
    first_occurrences(body_refs(document))
}

/// The body in block order: the text of each block that has some, the target of each
/// `link` block, and each divider. Properties and other blocks with no text are left out.
pub(crate) fn body_blocks_from_read(document: &Value) -> Vec<Block> {
    let Some(blocks) = document.get("blocks").and_then(Value::as_array) else {
        return Vec::new();
    };
    blocks
        .iter()
        .filter_map(|block| {
            match block.get("type").and_then(Value::as_str) {
                Some("link") => {
                    let id = block
                        .get("object_id")
                        .and_then(Value::as_str)
                        .filter(|id| !id.is_empty())?;
                    return Some(Block::Link(ObjectId::new(id.to_owned())));
                }
                Some("divider") => return Some(Block::Rule),
                _ => {}
            }
            let text = block
                .get("text")
                .and_then(Value::as_str)
                .filter(|text| !text.trim().is_empty())?;
            Some(Block::Text(text.to_owned()))
        })
        .collect()
}

/// The blocks of a document as they are written back into a copy: each block as read,
/// minus its `id` and `children`. The API takes a block without an id and gives it a new
/// one, and the read's flat list keeps the document order (`docs/API-NOTES.md`, "Block
/// copy, live").
pub(crate) fn blocks_for_copy(document: &Value) -> Vec<Value> {
    let Some(blocks) = document.get("blocks").and_then(Value::as_array) else {
        return Vec::new();
    };
    blocks
        .iter()
        .map(|block| {
            let mut block = block.clone();
            if let Some(object) = block.as_object_mut() {
                object.remove("id");
                object.remove("children");
            }
            block
        })
        .collect()
}

/// The card style and icon size of each body `link` block, by target. A target given
/// twice keeps its first style. A block with neither field is left out.
pub(crate) fn body_link_styles_from_read(document: &Value) -> BTreeMap<ObjectId, LinkStyle> {
    let Some(blocks) = document.get("blocks").and_then(Value::as_array) else {
        return BTreeMap::new();
    };
    let mut styles = BTreeMap::new();
    for block in blocks {
        if block.get("type").and_then(Value::as_str) != Some("link") {
            continue;
        }
        let Some(id) = block
            .get("object_id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
        else {
            continue;
        };
        let style = LinkStyle {
            card_style: text_field(block, "card_style"),
            icon_size: text_field(block, "icon_size"),
        };
        if style != LinkStyle::default() {
            styles.entry(ObjectId::new(id)).or_insert(style);
        }
    }
    styles
}

fn text_field(block: &Value, key: &str) -> Option<String> {
    block
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn body_refs(document: &Value) -> Vec<ObjectId> {
    let Some(blocks) = document.get("blocks").and_then(Value::as_array) else {
        return Vec::new();
    };
    blocks
        .iter()
        .filter(|block| block.get("type").and_then(Value::as_str) == Some("link"))
        .filter_map(|block| block.get("object_id").and_then(Value::as_str))
        .filter(|id| !id.is_empty())
        .map(ObjectId::new)
        .collect()
}

/// The block types whose `object_id` is a file object: a file, image, video, audio or PDF.
const FILE_BLOCK_TYPES: [&str; 5] = ["file", "image", "video", "audio", "pdf"];

/// True for a body block that points at a file object (`docs/API-NOTES.md`, "File block,
/// live spike").
pub fn is_file_block(block: &Value) -> bool {
    block
        .get("type")
        .and_then(Value::as_str)
        .is_some_and(|kind| FILE_BLOCK_TYPES.contains(&kind))
}

/// The file objects the body's file blocks point at, each once, in document order.
pub fn file_block_targets(blocks: &[Value]) -> Vec<ObjectId> {
    let targets = blocks
        .iter()
        .filter(|block| is_file_block(block))
        .filter_map(|block| block.get("object_id").and_then(Value::as_str))
        .filter(|id| !id.is_empty())
        .map(ObjectId::new)
        .collect();
    first_occurrences(targets)
}

/// The IDs in a property value: a string, or an array of strings. Anything else is ignored.
fn ids_in(value: &Value) -> Vec<ObjectId> {
    match value {
        Value::String(id) if !id.is_empty() => vec![ObjectId::new(id.as_str())],
        Value::Array(items) => items
            .iter()
            .filter_map(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(ObjectId::new)
            .collect(),
        _ => Vec::new(),
    }
}

/// Keeps the first occurrence of each ID, in order.
fn first_occurrences(ids: Vec<ObjectId>) -> Vec<ObjectId> {
    let mut seen = BTreeSet::new();
    ids.into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect()
}

#[cfg(test)]
mod tests {
    use anyterm_core::body_link::LinkStyle;
    use anyterm_core::props::reference_keys;
    use anyterm_core::Property;
    use serde_json::json;

    use super::*;

    /// Object reads shaped like the object endpoint's response: `a` links to `b` by a
    /// property and by a body block.
    const OBJECT_A: &str = r#"{"id":"object-a","type":"task","properties":{"name":"object-a","linked_projects":["bafyreiawvf3e2kgzsaf5mhovlhdblhazopd4773ong3qf32bshtffedy44"]},"blocks":[{"id":"b1","type":"link","object_id":"bafyreiawvf3e2kgzsaf5mhovlhdblhazopd4773ong3qf32bshtffedy44"}]}"#;
    const OBJECT_B: &str = r#"{"id":"bafyreiawvf3e2kgzsaf5mhovlhdblhazopd4773ong3qf32bshtffedy44","type":"task","properties":{"name":"object-b"}}"#;
    /// Property definitions in the same shape as the properties endpoint's `data` list.
    const SPACE_PROPERTIES: &str = r#"{"data":[{"key":"assignee","name":"Assignee","format":"objects"},{"key":"backlinks","name":"Backlinks","format":"objects"},{"key":"creator","name":"Created by","format":"objects"},{"key":"done","name":"Done","format":"checkbox"},{"key":"last_modified_by","name":"Last modified by","format":"objects"},{"key":"linked_projects","name":"Linked projects","format":"objects"}]}"#;

    const ID_B: &str = "bafyreiawvf3e2kgzsaf5mhovlhdblhazopd4773ong3qf32bshtffedy44";

    fn space() -> SpaceId {
        SpaceId::new("space")
    }

    fn id(value: &str) -> ObjectId {
        ObjectId::new(value)
    }

    #[test]
    fn body_blocks_keep_the_document_order_of_text_and_links() {
        let document = json!({"blocks": [
            {"type": "property"},
            {"type": "heading_2", "text": "Details"},
            {"type": "divider"},
            {"type": "link", "object_id": "b"},
            {"type": "paragraph", "text": "Mention <mention object_id=\"c\">C</mention>."},
            {"type": "link", "object_id": "d"},
        ]});
        assert_eq!(
            body_blocks_from_read(&document),
            vec![
                Block::Text("Details".into()),
                Block::Rule,
                Block::Link(id("b")),
                Block::Text("Mention <mention object_id=\"c\">C</mention>.".into()),
                Block::Link(id("d")),
            ]
        );
    }

    fn keys(list: &[&str]) -> BTreeSet<String> {
        list.iter().map(|k| k.to_string()).collect()
    }

    /// The space's real property definitions, as `Backend::properties` returns them.
    fn space_definitions() -> Vec<Property> {
        let parsed: Value = serde_json::from_str(SPACE_PROPERTIES).expect("fixture is JSON");
        parsed["data"]
            .as_array()
            .expect("fixture has a data list")
            .iter()
            .map(|row| Property {
                key: row["key"].as_str().expect("key").to_owned(),
                name: row["name"].as_str().expect("name").to_owned(),
                format: row["format"].as_str().expect("format").to_owned(),
            })
            .collect()
    }

    #[test]
    fn a_mention_in_the_body_is_an_outgoing_reference_even_across_spaces() {
        let document = json!({
            "type": "task",
            "properties": { "name": "with a mention" },
            "blocks": [
                { "type": "paragraph", "text": "See <mention object_id=\"other-space-id\">Other</mention>." }
            ]
        });
        let node = node_from_read(&space(), &id("a"), &document, &BTreeSet::new());
        assert_eq!(node.refs, vec![id("other-space-id")]);
        assert_eq!(mentions_from_read(&document)[0].text, "Other");
    }

    #[test]
    fn a_live_read_gives_its_property_and_body_link() {
        let document: Value = serde_json::from_str(OBJECT_A).expect("fixture is JSON");
        let node = node_from_read(&space(), &id("a"), &document, &keys(&["linked_projects"]));
        assert_eq!(node.type_key, "task");
        assert_eq!(node.name, "object-a");
        // Linked once through the property and once through a block: listed once.
        assert_eq!(node.refs, vec![id(ID_B)]);
    }

    #[test]
    fn an_object_with_no_links_has_no_refs() {
        let document: Value = serde_json::from_str(OBJECT_B).expect("fixture is JSON");
        let node = node_from_read(&space(), &id(ID_B), &document, &keys(&["linked_projects"]));
        assert!(node.refs.is_empty());
    }

    #[test]
    fn the_space_definitions_give_the_outgoing_keys() {
        let outgoing = reference_keys(&space_definitions());
        assert!(outgoing.contains("linked_projects"));
        assert!(outgoing.contains("assignee"));
        assert!(!outgoing.contains("backlinks"));
        assert!(!outgoing.contains("creator"));
        assert!(!outgoing.contains("last_modified_by"));
    }

    #[test]
    fn only_listed_property_keys_count() {
        let document = json!({
            "type": "task",
            "properties": { "linked_projects": [ID_B], "notes": [ID_B] }
        });
        let node = node_from_read(&space(), &id("a"), &document, &keys(&["linked_projects"]));
        assert_eq!(node.refs, vec![id(ID_B)]);
    }

    #[test]
    fn a_string_and_an_array_both_count() {
        let document = json!({
            "type": "task",
            "properties": { "assignee": ID_B, "linked_projects": ["x1", "x2"] }
        });
        let node = node_from_read(
            &space(),
            &id("a"),
            &document,
            &keys(&["assignee", "linked_projects"]),
        );
        assert_eq!(node.refs, vec![id(ID_B), id("x1"), id("x2")]);
    }

    #[test]
    fn null_and_empty_values_are_ignored() {
        let document = json!({
            "type": "task",
            "properties": { "linked_projects": null, "assignee": "", "done": true }
        });
        let node = node_from_read(
            &space(),
            &id("a"),
            &document,
            &keys(&["linked_projects", "assignee"]),
        );
        assert!(node.refs.is_empty());
    }

    #[test]
    fn body_link_styles_come_from_the_link_blocks() {
        let document = json!({
            "blocks": [
                { "id": "b1", "type": "link", "object_id": "x1", "card_style": "card", "icon_size": "small" },
                { "id": "b2", "type": "link", "object_id": "x2" },
                { "id": "b3", "type": "paragraph", "text": "no link" }
            ]
        });
        let styles = body_link_styles_from_read(&document);
        assert_eq!(
            styles.get(&id("x1")),
            Some(&LinkStyle {
                card_style: Some("card".into()),
                icon_size: Some("small".into()),
            })
        );
        assert!(!styles.contains_key(&id("x2")));
        assert_eq!(styles.len(), 1);
    }

    #[test]
    fn blocks_for_copy_keeps_each_block_without_its_id() {
        let document = json!({
            "type": "task",
            "blocks": [
                { "id": "b1", "type": "heading_1", "text": "Title" },
                { "id": "b2", "type": "link", "object_id": "x1", "card_style": "card" },
                { "id": "b3", "type": "divider", "children": [] }
            ]
        });
        assert_eq!(
            blocks_for_copy(&document),
            vec![
                json!({ "type": "heading_1", "text": "Title" }),
                json!({ "type": "link", "object_id": "x1", "card_style": "card" }),
                json!({ "type": "divider" }),
            ]
        );
    }

    #[test]
    fn only_link_blocks_count_as_body_links() {
        let document = json!({
            "type": "task",
            "blocks": [
                { "id": "b1", "type": "paragraph", "object_id": ID_B },
                { "id": "b2", "type": "link", "object_id": "x1" },
                { "id": "b3", "type": "link" }
            ]
        });
        let node = node_from_read(&space(), &id("a"), &document, &BTreeSet::new());
        assert_eq!(node.refs, vec![id("x1")]);
    }

    #[test]
    fn a_target_in_both_a_property_and_a_block_is_listed_once() {
        let document = json!({
            "type": "task",
            "properties": { "linked_projects": [ID_B] },
            "blocks": [{ "id": "b1", "type": "link", "object_id": ID_B }]
        });
        let node = node_from_read(&space(), &id("a"), &document, &keys(&["linked_projects"]));
        assert_eq!(node.refs, vec![id(ID_B)]);
    }

    #[test]
    fn the_node_takes_the_requested_id_and_space() {
        let document = json!({ "id": "other", "type": "note" });
        let node = node_from_read(&space(), &id("a"), &document, &BTreeSet::new());
        assert_eq!(node.id, id("a"));
        assert_eq!(node.space, space());
        assert_eq!(node.type_key, "note");
    }

    #[test]
    fn file_block_targets_lists_each_file_media_and_pdf_target_once() {
        let blocks = vec![
            json!({"type": "file", "object_id": "f1"}),
            json!({"type": "image", "object_id": "f2"}),
            json!({"type": "video", "object_id": "f3"}),
            json!({"type": "audio", "object_id": "f4"}),
            json!({"type": "pdf", "object_id": "f5"}),
            json!({"type": "link", "object_id": "l1"}),
            json!({"type": "bookmark", "object_id": "b1"}),
            json!({"type": "file", "object_id": "f1"}),
        ];

        assert_eq!(
            file_block_targets(&blocks),
            vec![id("f1"), id("f2"), id("f3"), id("f4"), id("f5")]
        );
    }

    #[test]
    fn a_file_object_does_not_count_its_own_file_block_as_a_reference() {
        // A file object's body is written by the API: its first block is the file itself.
        let document = json!({
            "id": "f",
            "type": "file",
            "properties": {"name": "manual.txt"},
            "blocks": [
                {"type": "file", "object_id": "f"},
                {"type": "paragraph", "text": "**File Information**"}
            ]
        });

        let node = node_from_read(&space(), &id("f"), &document, &BTreeSet::new());

        assert!(node.refs.is_empty(), "{:?}", node.refs);
    }

    #[test]
    fn a_node_read_holds_the_file_its_blocks_point_at() {
        let document = json!({
            "id": "a",
            "type": "page",
            "properties": {"name": "a"},
            "blocks": [{"type": "file", "object_id": "f1"}]
        });

        let node = node_from_read(&space(), &id("a"), &document, &BTreeSet::new());

        assert_eq!(node.refs, vec![id("f1")]);
    }
}
