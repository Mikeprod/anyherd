use super::*;

use crate::ObjectId;

fn property(key: &str, name: &str, format: &str) -> Property {
    Property {
        key: key.into(),
        name: name.into(),
        format: format.into(),
    }
}

fn id(value: &str) -> ObjectId {
    ObjectId::new(value)
}

fn keys(list: &[Property]) -> Vec<&str> {
    list.iter().map(|p| p.key.as_str()).collect()
}

#[test]
fn only_confirmed_formats_are_writable() {
    let props = vec![
        property("done", "Done", "checkbox"),
        property("status", "Status", "select"),
        property("description", "Description", "text"),
    ];
    assert_eq!(keys(&writable_properties(&props)), ["done", "description"]);
}

#[test]
fn type_properties_keeps_keys_every_type_defines_in_the_first_types_order() {
    let props = vec![
        property("description", "Description", "text"),
        property("done", "Done", "checkbox"),
        property("size", "Size", "number"),
        property("status", "Status", "select"),
    ];
    let task = vec![
        "description".into(),
        "done".into(),
        "status".into(),
        "size".into(),
    ];
    let note = vec!["size".into(), "description".into()];
    let picked = type_properties(&props, &[task, note]);
    assert_eq!(keys(&picked), ["description", "size"]);
}

#[test]
fn type_properties_drops_keys_the_space_does_not_have_or_cannot_write() {
    let props = vec![property("status", "Status", "select")];
    let lists = vec![vec!["status".into(), "ghost".into()]];
    assert!(type_properties(&props, &lists).is_empty());
}

#[test]
fn no_types_means_nothing_is_defined() {
    let props = vec![property("done", "Done", "checkbox")];
    assert!(type_properties(&props, &[]).is_empty());
}

#[test]
fn writable_formats_parse_their_values() {
    assert_eq!(
        value_for_format("d", "checkbox", " true "),
        Ok(PropertyValue::Checkbox(true))
    );
    assert_eq!(
        value_for_format("n", "number", "2.5"),
        Ok(PropertyValue::Number(2.5))
    );
    assert_eq!(
        value_for_format("t", "text", "hello world"),
        Ok(PropertyValue::Text("hello world".into()))
    );
}

#[test]
fn empty_text_is_refused() {
    assert_eq!(
        value_for_format("t", "text", "   "),
        Err(PropertyError::EmptyValue)
    );
}

#[test]
fn bad_values_for_their_format_are_errors() {
    assert!(matches!(
        value_for_format("d", "checkbox", "yes"),
        Err(PropertyError::NotABoolean { .. })
    ));
    assert!(matches!(
        value_for_format("n", "number", "NaN"),
        Err(PropertyError::NotANumber { .. })
    ));
    assert!(matches!(
        value_for_format("n", "number", "twelve"),
        Err(PropertyError::NotANumber { .. })
    ));
}

#[test]
fn formats_without_a_confirmed_shape_are_refused() {
    assert_eq!(
        value_for_format("s", "select", "x"),
        Err(PropertyError::UnsupportedFormat("select".into()))
    );
    assert_eq!(
        value_for_format("d", "date", "2026-01-01"),
        Err(PropertyError::UnsupportedFormat("date".into()))
    );
}

#[test]
fn plan_writes_only_objects_whose_value_would_change() {
    let done = PropertyValue::Checkbox(true);
    let current = vec![
        (id("o1"), Some(PropertyValue::Checkbox(false))),
        (id("o2"), Some(PropertyValue::Checkbox(true))),
        (id("o3"), None),
    ];
    let plan = plan_set("done", &done, &current);
    assert_eq!(plan.writes(), vec![id("o1"), id("o3")]);
    assert_eq!(plan.rows.len(), 3, "unchanged rows stay in the preview");
    assert!(!plan.rows[1].changes);
}

#[test]
fn plan_with_no_changes_writes_nothing() {
    let value = PropertyValue::Text("x".into());
    let current = vec![(id("o1"), Some(PropertyValue::Text("x".into())))];
    assert!(plan_set("owner", &value, &current).writes().is_empty());
}

#[test]
fn a_text_value_is_not_equal_to_a_number_with_the_same_look() {
    let value = PropertyValue::Text("3".into());
    let current = vec![(id("o1"), Some(PropertyValue::Number(3.0)))];
    assert_eq!(plan_set("k", &value, &current).writes(), vec![id("o1")]);
}

#[test]
fn values_display_for_the_preview() {
    assert_eq!(PropertyValue::Text("a".into()).to_string(), "\"a\"");
    assert_eq!(PropertyValue::Checkbox(false).to_string(), "false");
    assert_eq!(PropertyValue::Number(2.0).to_string(), "2");
}

#[test]
fn the_outgoing_keys_are_the_object_formats_that_are_links() {
    let defs = vec![
        property("linked_projects", "Linked", "objects"),
        property("assignee", "Assignee", "objects"),
        property("backlinks", "Backlinks", "objects"),
        property("creator", "Creator", "objects"),
        property("last_modified_by", "Modified by", "objects"),
        property("type", "Type", "objects"),
        property("done", "Done", "checkbox"),
    ];
    let keys: Vec<String> = reference_keys(&defs).into_iter().collect();
    assert_eq!(keys, ["assignee", "linked_projects"]);
}

#[test]
fn the_fields_the_api_sets_itself_are_not_copied() {
    for key in [
        "origin",
        "creator",
        "created_date",
        "last_modified_by",
        "last_modified_date",
        "resolved_layout",
    ] {
        assert!(is_api_owned_property(key), "{key} is set by the API");
    }
    assert!(!is_api_owned_property("description"));
    assert!(!is_api_owned_property("done"));
}
