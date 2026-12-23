use super::*;

use anyherd_core::{ObjectType, Space, SpaceId};

use serde_json::Value;

// Synthetic payload shaped like the v2 spec's ListResponse-SpaceRow.
#[test]
fn parses_space_list_and_ignores_unknown_fields() {
    let json = r#"{
        "data": [{"id": "bafy-work", "name": "Work", "description": "", "icon_image": null}],
        "total": 1, "offset": 0, "limit": 25,
        "has_more": false, "has_not_granted_spaces": false
    }"#;
    let page: ListResponse<SpaceRow> = serde_json::from_str(json).unwrap();
    assert!(!page.has_more);
    let spaces: Vec<Space> = page.data.into_iter().map(Space::from).collect();
    assert_eq!(spaces[0].id.as_str(), "bafy-work");
    assert_eq!(spaces[0].name, "Work");
}

#[test]
fn object_row_takes_the_requested_space() {
    let row = ObjectRow {
        id: "obj-1".into(),
        name: "Task".into(),
        type_key: "task".into(),
    };
    let space = SpaceId::new("bafy-work");
    let summary = row.into_summary(&space);
    assert_eq!(summary.space, space);
    assert_eq!(summary.name, "Task");
}

#[test]
fn object_rows_carry_their_type_key() {
    let row: ObjectRow =
        serde_json::from_str(r#"{"id": "o1", "name": "x", "type": "task"}"#).unwrap();
    assert_eq!(row.into_summary(&SpaceId::new("s1")).type_key, "task");
}

#[test]
fn defined_keys_are_the_type_settings_property_definitions() {
    // Shape of the live `task` document: `type_settings.property_definitions`
    // lists what the type defines. The `dataview` view columns are ignored.
    let document: Value = serde_json::from_str(
        r#"{"kind":"object_type",
            "type_settings":{"property_definitions":[
                {"property":"done","format":"checkbox"},
                {"property":"status","format":"select"}]},
            "blocks":[{"type":"dataview","properties":[
                {"property":"description","format":"text"}]}]}"#,
    )
    .unwrap();
    assert_eq!(defined_keys(&document), ["done", "status"]);
}

#[test]
fn a_type_without_definitions_defines_nothing() {
    let document: Value = serde_json::from_str(r#"{"blocks":[{"type":"header"}]}"#).unwrap();
    assert!(defined_keys(&document).is_empty());
}

#[test]
fn missing_name_defaults_to_empty() {
    let row: ObjectRow = serde_json::from_str(r#"{"id": "obj-2"}"#).unwrap();
    assert_eq!(row.name, "");
}

#[test]
fn type_row_maps_key_and_name() {
    let json = r#"{"data": [{"key": "task", "name": "Task"}], "has_more": false}"#;
    let page: ListResponse<TypeRow> = serde_json::from_str(json).unwrap();
    let types: Vec<ObjectType> = page.data.into_iter().map(ObjectType::from).collect();
    assert_eq!(
        types,
        vec![ObjectType {
            key: "task".into(),
            name: "Task".into()
        }]
    );
}

#[test]
fn an_emoji_icon_is_read_and_a_named_or_missing_one_is_not() {
    let emoji = serde_json::json!({"id": "o1", "icon": {"format": "emoji", "emoji": "\u{1F4F0}"}});
    let named = serde_json::json!({"id": "o1", "icon": {"format": "icon", "name": "star", "color": "yellow"}});
    let none = serde_json::json!({"id": "o1"});

    assert_eq!(super::emoji_icon_of(&emoji), Some("\u{1F4F0}".to_owned()));
    assert_eq!(super::emoji_icon_of(&named), None);
    assert_eq!(super::emoji_icon_of(&none), None);
}
