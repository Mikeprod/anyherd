use super::*;

use serde_json::Value;

use anyterm_core::schema::PropertyDef;

/// The `task` type of the scratch space, saved from a live read (docs/fixtures/types).
const TASK_TYPE: &str = include_str!("../../../../docs/fixtures/types/scratch-task-type.json");

#[test]
fn a_live_type_gives_each_property_with_its_format() {
    let document: Value = serde_json::from_str(TASK_TYPE).expect("fixture is JSON");
    let defs = defined_properties(&document);
    assert!(defs.contains(&PropertyDef::new("done", "checkbox")));
    assert!(defs.contains(&PropertyDef::new("status", "select")));
    assert!(defs.contains(&PropertyDef::new("linked_projects", "objects")));
    assert!(defs.iter().all(|d| !d.format.is_empty()));
}

#[test]
fn an_entry_without_a_format_or_key_is_skipped() {
    let document = serde_json::json!({
        "type_settings": { "property_definitions": [
            { "property": "done" },
            { "format": "text" },
            { "property": "due_date", "format": "date" }
        ]}
    });
    assert_eq!(
        defined_properties(&document),
        vec![PropertyDef::new("due_date", "date")]
    );
}

#[test]
fn a_document_without_definitions_gives_none() {
    assert!(defined_properties(&serde_json::json!({})).is_empty());
}

#[test]
fn a_definition_keeps_its_section_and_one_without_has_none() {
    let document = serde_json::json!({
        "type_settings": { "property_definitions": [
            { "property": "type", "format": "objects", "section": "featured" },
            { "property": "last_modified_date", "format": "date", "section": "hidden" },
            { "property": "done", "format": "checkbox" }
        ]}
    });
    assert_eq!(
        defined_properties(&document),
        vec![
            PropertyDef::new("type", "objects").with_section("featured"),
            PropertyDef::new("last_modified_date", "date").with_section("hidden"),
            PropertyDef::new("done", "checkbox"),
        ]
    );
}

#[test]
fn the_plural_name_is_read_from_the_type_settings() {
    let document = serde_json::json!({
        "type_settings": { "api_key": "manual_v_1_type", "plural_name": "manual-types" }
    });
    assert_eq!(plural_name_of(&document), Some("manual-types".to_owned()));
}

#[test]
fn a_type_without_a_plural_name_or_with_an_empty_one_has_none() {
    assert_eq!(
        plural_name_of(&serde_json::json!({ "type_settings": {} })),
        None
    );
    let empty = serde_json::json!({ "type_settings": { "plural_name": "" } });
    assert_eq!(plural_name_of(&empty), None);
}
