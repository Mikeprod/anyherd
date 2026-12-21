use super::*;

#[test]
pub(super) fn a_missing_type_is_absent() {
    let source = defs(&[("done", "checkbox")]);
    assert_eq!(check_type(&source, None), TypeCheck::Absent);
}

#[test]
pub(super) fn the_same_properties_in_the_same_formats_are_the_same() {
    let source = defs(&[("done", "checkbox"), ("status", "select")]);
    let target = defs(&[("status", "select"), ("done", "checkbox")]);
    assert_eq!(check_type(&source, Some(&target)), TypeCheck::Same);
}

#[test]
pub(super) fn extra_target_properties_do_not_matter() {
    let source = defs(&[("done", "checkbox")]);
    let target = defs(&[("done", "checkbox"), ("notes", "text")]);
    assert_eq!(check_type(&source, Some(&target)), TypeCheck::Same);
}

#[test]
pub(super) fn an_empty_source_type_is_the_same_as_any_target() {
    assert_eq!(
        check_type(&[], Some(&defs(&[("done", "checkbox")]))),
        TypeCheck::Same
    );
}

#[test]
pub(super) fn properties_the_target_lacks_need_creating() {
    let source = defs(&[("done", "checkbox"), ("due", "date")]);
    let target = defs(&[("done", "checkbox")]);
    assert_eq!(
        check_type(&source, Some(&target)),
        TypeCheck::NeedsProperties(defs(&[("due", "date")]))
    );
}

#[test]
pub(super) fn a_format_mismatch_is_a_conflict() {
    let source = defs(&[("status", "select")]);
    let target = defs(&[("status", "text")]);
    assert_eq!(
        check_type(&source, Some(&target)),
        TypeCheck::Conflict {
            keys: vec!["status".to_owned()],
            missing: vec![],
        }
    );
}

#[test]
pub(super) fn a_conflict_also_lists_the_missing_properties() {
    let source = defs(&[("status", "select"), ("due", "date")]);
    let target = defs(&[("status", "text")]);
    assert_eq!(
        check_type(&source, Some(&target)),
        TypeCheck::Conflict {
            keys: vec!["status".to_owned()],
            missing: defs(&[("due", "date")]),
        }
    );
}
