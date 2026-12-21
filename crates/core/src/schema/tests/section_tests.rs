use super::*;

#[test]
pub(super) fn a_new_property_definition_has_no_section() {
    assert_eq!(PropertyDef::new("done", "checkbox").section, None);
}

#[test]
pub(super) fn a_created_type_keeps_the_section_of_each_property() {
    // The header shows the `featured` properties, and `hidden` ones stay out of
    // the object. Without the section the copy shows them all in the body.
    let source = vec![
        PropertyDef::new("type", "objects").with_section("featured"),
        PropertyDef::new("done", "checkbox"),
        PropertyDef::new("last_modified_date", "date").with_section("hidden"),
    ];
    let check = check_type(&source, None);
    let space = vec![
        PropertyDef::new("type", "objects"),
        PropertyDef::new("done", "checkbox"),
        PropertyDef::new("last_modified_date", "date"),
    ];
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &space),
        Ok(vec![SchemaStep::CreateType {
            key: "task".into(),
            name: "Task".into(),
            properties: source.clone(),
            plural_name: None,
        }])
    );
}

#[test]
pub(super) fn a_property_added_to_an_existing_type_keeps_its_section() {
    let source = vec![
        PropertyDef::new("done", "checkbox"),
        PropertyDef::new("due", "date").with_section("featured"),
    ];
    let target = vec![PropertyDef::new("done", "checkbox")];
    let check = check_type(&source, Some(&target));
    let space = vec![PropertyDef::new("due", "date")];
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &space),
        Ok(vec![SchemaStep::AddProperty {
            type_key: "task".into(),
            key: "due".into(),
            format: "date".into(),
            section: Some("featured".into()),
        }])
    );
}

#[test]
pub(super) fn a_built_in_mapping_keeps_the_section() {
    let source = vec![PropertyDef::new("lastOpenedDate", "date").with_section("hidden")];
    let space = vec![PropertyDef::new("last_opened_date", "date")];
    assert_eq!(
        map_built_in_keys(&source, &space),
        vec![PropertyDef::new("last_opened_date", "date").with_section("hidden")]
    );
}
