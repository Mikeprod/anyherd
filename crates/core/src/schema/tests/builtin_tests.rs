use super::*;

#[test]
pub(super) fn a_source_built_in_key_maps_to_the_target_built_in_key() {
    // The source type names the built-in "Last opened date" as `lastOpenedDate`.
    // The target has the same built-in as `last_opened_date`, and the API refuses
    // to create a property under the camel-case key (`docs/API-NOTES.md`).
    let source = defs(&[("lastOpenedDate", "date")]);
    let space = defs(&[("last_opened_date", "date")]);
    assert_eq!(
        map_built_in_keys(&source, &space),
        defs(&[("last_opened_date", "date")])
    );
}

#[test]
pub(super) fn a_built_in_key_the_target_lacks_is_left_alone() {
    let source = defs(&[("lastOpenedDate", "date")]);
    let space = defs(&[("done", "checkbox")]);
    assert_eq!(map_built_in_keys(&source, &space), source);
}

#[test]
pub(super) fn a_key_the_target_already_uses_is_left_alone() {
    let source = defs(&[("done", "checkbox"), ("due_date", "date")]);
    let space = defs(&[("due_date", "date"), ("done", "checkbox")]);
    assert_eq!(map_built_in_keys(&source, &space), source);
}

#[test]
pub(super) fn a_mapped_built_in_is_created_as_the_target_key_and_not_again() {
    // Without the mapping the planner would plan `CreateProperty lastOpenedDate`,
    // which the API refuses. With it the type names the built-in and nothing is
    // created.
    let source = map_built_in_keys(
        &defs(&[("lastOpenedDate", "date")]),
        &defs(&[("last_opened_date", "date")]),
    );
    let check = check_type(&source, None);
    assert_eq!(
        creation_steps(
            "manual_v_1_type",
            "manual-v1-type",
            &source,
            &check,
            &defs(&[("last_opened_date", "date")]),
        ),
        Ok(vec![SchemaStep::CreateType {
            key: "manual_v_1_type".into(),
            name: "manual-v1-type".into(),
            properties: vec![PropertyDef::new("last_opened_date", "date")],
            plural_name: None,
        }])
    );
}

#[test]
pub(super) fn a_target_type_that_names_the_built_in_in_camel_case_matches_the_source() {
    // The target type was made with the camel-case key, which the app shows as the
    // snake-case key. The source names it the same way, after its own mapping.
    let source = defs(&[("lastOpenedDate", "date")]);
    let target = defs(&[("lastOpenedDate", "date")]);
    let space = defs(&[("last_opened_date", "date")]);
    let (source, target) = align_built_in_keys(&source, Some(&target), &space);
    assert_eq!(check_type(&source, target.as_deref()), TypeCheck::Same);
}

#[test]
pub(super) fn aligning_with_no_target_type_keeps_the_target_absent() {
    let source = defs(&[("lastOpenedDate", "date")]);
    let space = defs(&[("last_opened_date", "date")]);
    let (source, target) = align_built_in_keys(&source, None, &space);
    assert_eq!(target, None);
    assert_eq!(source, defs(&[("last_opened_date", "date")]));
}
