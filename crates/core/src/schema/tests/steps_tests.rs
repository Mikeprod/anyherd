use super::*;

#[test]
pub(super) fn a_matching_type_needs_no_steps() {
    let source = defs(&[("done", "checkbox")]);
    let check = check_type(&source, Some(&source));
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &[]),
        Ok(vec![])
    );
}

#[test]
pub(super) fn an_absent_type_gets_its_missing_properties_first_then_the_type() {
    let (source, space) = step_defs();
    let check = check_type(&source, None);
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &space),
        Ok(vec![
            SchemaStep::CreateProperty {
                key: "due".into(),
                format: "date".into()
            },
            SchemaStep::CreateType {
                key: "task".into(),
                name: "Task".into(),
                properties: vec![
                    PropertyDef::new("done", "checkbox"),
                    PropertyDef::new("due", "date")
                ],
                plural_name: None,
            },
        ])
    );
}

#[test]
pub(super) fn an_absent_type_reuses_properties_the_space_already_has() {
    let source = defs(&[("done", "checkbox")]);
    let check = check_type(&source, None);
    let steps = creation_steps("task", "Task", &source, &check, &source).unwrap();
    assert_eq!(
        steps,
        vec![SchemaStep::CreateType {
            key: "task".into(),
            name: "Task".into(),
            properties: vec![PropertyDef::new("done", "checkbox")],
            plural_name: None,
        }]
    );
}

#[test]
pub(super) fn a_space_property_in_another_format_stops_the_plan() {
    let source = defs(&[("due", "date")]);
    let check = check_type(&source, None);
    let space = defs(&[("due", "text")]);
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &space),
        Err(SchemaError::FormatClash {
            key: "due".into(),
            have: "text".into(),
            want: "date".into(),
        })
    );
}

#[test]
pub(super) fn missing_properties_add_to_the_existing_type() {
    let (source, target) = step_defs();
    let check = check_type(&source, Some(&target));
    let space = defs(&[("due", "date")]);
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &space),
        Ok(vec![SchemaStep::AddProperty {
            type_key: "task".into(),
            key: "due".into(),
            format: "date".into(),
            section: None,
        }])
    );
}

#[test]
pub(super) fn a_select_property_the_space_lacks_is_unsupported() {
    let source = defs(&[("status", "select")]);
    let check = check_type(&source, None);
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &[]),
        Err(SchemaError::Unsupported {
            key: "status".into(),
            format: "select".into(),
        })
    );
}

#[test]
pub(super) fn a_select_property_the_space_has_is_added_without_options() {
    let source = defs(&[("status", "select")]);
    let check = check_type(&source, None);
    let space = defs(&[("status", "select")]);
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &space).unwrap(),
        vec![SchemaStep::CreateType {
            key: "task".into(),
            name: "Task".into(),
            properties: vec![PropertyDef::new("status", "select")],
            plural_name: None,
        }]
    );
}

#[test]
pub(super) fn a_conflict_is_left_to_phase_two() {
    let source = defs(&[("status", "select")]);
    let target = defs(&[("status", "text")]);
    let check = check_type(&source, Some(&target));
    assert_eq!(
        creation_steps("task", "Task", &source, &check, &[]),
        Err(SchemaError::Conflict {
            keys: vec!["status".into()]
        })
    );
}

#[test]
pub(super) fn two_types_sharing_a_new_property_create_it_once_and_first() {
    let a = vec![
        SchemaStep::CreateProperty {
            key: "due".into(),
            format: "date".into(),
        },
        SchemaStep::CreateType {
            key: "task".into(),
            name: "Task".into(),
            properties: vec![PropertyDef::new("due", "date")],
            plural_name: None,
        },
    ];
    let b = vec![
        SchemaStep::CreateProperty {
            key: "due".into(),
            format: "date".into(),
        },
        SchemaStep::CreateType {
            key: "note".into(),
            name: "Note".into(),
            properties: vec![PropertyDef::new("due", "date")],
            plural_name: None,
        },
    ];
    assert_eq!(
        order_steps(vec![a, b]),
        vec![
            SchemaStep::CreateProperty {
                key: "due".into(),
                format: "date".into()
            },
            SchemaStep::CreateType {
                key: "task".into(),
                name: "Task".into(),
                properties: vec![PropertyDef::new("due", "date")],
                plural_name: None,
            },
            SchemaStep::CreateType {
                key: "note".into(),
                name: "Note".into(),
                properties: vec![PropertyDef::new("due", "date")],
                plural_name: None,
            },
        ]
    );
}

#[test]
pub(super) fn a_property_is_created_before_it_is_added_to_a_type() {
    let a = vec![
        SchemaStep::AddProperty {
            type_key: "task".into(),
            key: "due".into(),
            format: "date".into(),
            section: None,
        },
        SchemaStep::CreateProperty {
            key: "due".into(),
            format: "date".into(),
        },
    ];
    let ordered = order_steps(vec![a]);
    assert!(matches!(ordered[0], SchemaStep::CreateProperty { .. }));
    assert!(matches!(ordered[1], SchemaStep::AddProperty { .. }));
}

#[test]
pub(super) fn the_same_add_twice_is_kept_once() {
    let add = SchemaStep::AddProperty {
        type_key: "task".into(),
        key: "due".into(),
        format: "date".into(),
        section: None,
    };
    assert_eq!(
        order_steps(vec![vec![add.clone()], vec![add.clone()]]),
        vec![add]
    );
}
