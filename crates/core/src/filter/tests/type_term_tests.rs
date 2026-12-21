use super::*;

#[test]
pub(super) fn type_term_resolves_to_a_key() {
    let types = [
        object_type("task", "Task"),
        object_type("note", "Note"),
        object_type("task-list", "Task list"),
    ];
    assert_eq!(
        parse("type=task").unwrap().type_key(&types),
        Ok(Some("task".into()))
    );
    assert_eq!(
        parse("type:note").unwrap().type_key(&types),
        Ok(Some("note".into()))
    );
    assert_eq!(
        parse("type=Note").unwrap().type_key(&types),
        Ok(Some("note".into()))
    );
}

#[test]
pub(super) fn an_exact_key_wins_over_substring_matches() {
    let types = [
        object_type("task", "Task"),
        object_type("task-list", "Task list"),
    ];
    assert_eq!(
        parse("type:task").unwrap().type_key(&types),
        Ok(Some("task".into()))
    );
}

#[test]
pub(super) fn types_sharing_a_name_resolve_by_key() {
    let types = [
        object_type("article", "Article"),
        object_type("article_2", "Article"),
    ];
    assert_eq!(
        parse("type:article").unwrap().type_key(&types),
        Ok(Some("article".into()))
    );
    assert_eq!(
        parse("type=article_2").unwrap().type_key(&types),
        Ok(Some("article_2".into()))
    );
    assert_eq!(
        parse("type=Article").unwrap().type_key(&types),
        Ok(Some("article".into()))
    );
}

#[test]
pub(super) fn a_name_shared_by_several_types_is_ambiguous() {
    let types = [object_type("a1", "Article"), object_type("a2", "Article")];
    assert_eq!(
        parse("type=Article").unwrap().type_key(&types),
        Err(FilterError::AmbiguousType {
            value: "Article".into(),
            keys: vec!["a1".into(), "a2".into()],
        })
    );
}

#[test]
pub(super) fn a_substring_matching_several_types_is_ambiguous() {
    let types = [object_type("task-a", "Work"), object_type("task-b", "Home")];
    assert_eq!(
        parse("type:task").unwrap().type_key(&types),
        Err(FilterError::AmbiguousType {
            value: "task".into(),
            keys: vec!["task-a".into(), "task-b".into()],
        })
    );
}

#[test]
pub(super) fn equals_never_falls_back_to_substring() {
    let types = [object_type("task-list", "Task list")];
    assert_eq!(
        parse("type=task").unwrap().type_key(&types),
        Err(FilterError::NoType("task".into()))
    );
}

#[test]
pub(super) fn type_term_that_matches_nothing_is_an_error() {
    let types = [object_type("task", "Task")];
    assert_eq!(
        parse("type:nope").unwrap().type_key(&types),
        Err(FilterError::NoType("nope".into()))
    );
}

#[test]
pub(super) fn no_type_term_means_no_type_key() {
    let types = [object_type("task", "Task")];
    assert_eq!(parse("name:x").unwrap().type_key(&types), Ok(None));
    assert!(!parse("name:x").unwrap().has_type_term());
    assert!(parse("type:task").unwrap().has_type_term());
}

#[test]
pub(super) fn type_terms_are_left_to_the_backend_query() {
    // The list is already filtered by type on the server, so the local
    // match skips the type term rather than rejecting every object.
    assert!(parse("type:task").unwrap().matches(&object("x"), "Work"));
}
