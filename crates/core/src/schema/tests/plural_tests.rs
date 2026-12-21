use super::*;

#[test]
pub(super) fn a_created_type_takes_the_source_plural_name() {
    let steps = vec![SchemaStep::CreateType {
        key: "manual_v_1_type".into(),
        name: "manual-v1-type".into(),
        properties: vec![PropertyDef::new("done", "checkbox")],
        plural_name: None,
    }];
    assert_eq!(
        with_plural_name(steps, Some("manual-types")),
        vec![SchemaStep::CreateType {
            key: "manual_v_1_type".into(),
            name: "manual-v1-type".into(),
            properties: vec![PropertyDef::new("done", "checkbox")],
            plural_name: Some("manual-types".into()),
        }]
    );
}

#[test]
pub(super) fn a_source_without_a_plural_name_leaves_the_steps_alone() {
    let steps = vec![SchemaStep::CreateProperty {
        key: "due".into(),
        format: "date".into(),
    }];
    assert_eq!(with_plural_name(steps.clone(), None), steps);
}

#[test]
pub(super) fn only_the_type_creation_takes_the_plural_name() {
    let add = SchemaStep::AddProperty {
        type_key: "task".into(),
        key: "due".into(),
        format: "date".into(),
        section: None,
    };
    assert_eq!(
        with_plural_name(vec![add.clone()], Some("Tasks")),
        vec![add]
    );
}
