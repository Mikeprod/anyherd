use super::*;

#[test]
pub(super) fn name_substring_ignores_case() {
    let filter = parse("name:roadmap").unwrap();
    assert!(filter.matches(&object("Write the Roadmap"), "Work"));
    assert!(!filter.matches(&object("Groceries"), "Work"));
}

#[test]
pub(super) fn name_equals_needs_the_whole_name() {
    let filter = parse("name=roadmap").unwrap();
    assert!(!filter.matches(&object("Write the Roadmap"), "Work"));
    assert!(parse(r#"name="write the roadmap""#)
        .unwrap()
        .matches(&object("Write the Roadmap"), "Work"));
}

#[test]
pub(super) fn negation_inverts_a_match() {
    let filter = parse("-name:draft").unwrap();
    assert!(filter.matches(&object("Final"), "Work"));
    assert!(!filter.matches(&object("Draft 2"), "Work"));
}

#[test]
pub(super) fn space_term_compares_the_space_name() {
    assert!(parse("space:work").unwrap().matches(&object("x"), "Work"));
    assert!(!parse("space:personal")
        .unwrap()
        .matches(&object("x"), "Work"));
}

#[test]
pub(super) fn all_terms_must_match() {
    let filter = parse("name:roadmap space:work").unwrap();
    assert!(filter.matches(&object("Roadmap"), "Work"));
    assert!(!filter.matches(&object("Roadmap"), "Personal"));
    assert!(!filter.matches(&object("Groceries"), "Work"));
}

#[test]
pub(super) fn empty_filter_matches_everything() {
    assert!(parse("").unwrap().matches(&object("anything"), ""));
}
