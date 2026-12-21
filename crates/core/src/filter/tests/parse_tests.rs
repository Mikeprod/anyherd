use super::*;

#[test]
pub(super) fn empty_input_is_an_empty_filter() {
    assert!(parse("").unwrap().is_empty());
    assert!(parse("   \t ").unwrap().is_empty());
}

#[test]
pub(super) fn colon_is_substring_and_equals_is_exact() {
    assert_eq!(
        terms_of("name:road name=Roadmap"),
        vec![
            term(Key::Name, Op::Contains, "road", false),
            term(Key::Name, Op::Equals, "Roadmap", false),
        ]
    );
}

#[test]
pub(super) fn minus_negates_a_term() {
    assert_eq!(
        terms_of("-name:draft -status=done"),
        vec![
            term(Key::Name, Op::Contains, "draft", true),
            term(Key::Status, Op::Equals, "done", true),
        ]
    );
}

#[test]
pub(super) fn archived_is_a_flag_with_or_without_minus() {
    assert_eq!(
        terms_of("archived -archived"),
        vec![
            term(Key::Archived, Op::Flag, "", false),
            term(Key::Archived, Op::Flag, "", true),
        ]
    );
}

#[test]
pub(super) fn quoted_values_keep_their_spaces() {
    assert_eq!(
        terms_of(r#"name:"road map" space:"My Work""#),
        vec![
            term(Key::Name, Op::Contains, "road map", false),
            term(Key::Space, Op::Contains, "My Work", false),
        ]
    );
}

#[test]
pub(super) fn only_the_first_separator_splits_key_from_value() {
    assert_eq!(
        terms_of("name:a:b"),
        vec![term(Key::Name, Op::Contains, "a:b", false)]
    );
    assert_eq!(
        terms_of("name=a=b"),
        vec![term(Key::Name, Op::Equals, "a=b", false)]
    );
}

#[test]
pub(super) fn terms_split_on_any_whitespace_and_keep_their_order() {
    assert_eq!(
        terms_of("  type:task\ttag:urgent  -archived "),
        vec![
            term(Key::Type, Op::Contains, "task", false),
            term(Key::Tag, Op::Contains, "urgent", false),
            term(Key::Archived, Op::Flag, "", true),
        ]
    );
}

#[test]
pub(super) fn invalid_input_is_rejected_with_the_offending_term() {
    let cases = [
        ("foo:bar", FilterError::UnknownKey("foo".into())),
        ("Name:x", FilterError::UnknownKey("Name".into())),
        ("--name:x", FilterError::UnknownKey("-name".into())),
        ("name", FilterError::NotATerm("name".into())),
        ("-", FilterError::NotATerm("-".into())),
        ("name:", FilterError::EmptyValue("name:".into())),
        ("name:\"\"", FilterError::EmptyValue("name:\"\"".into())),
        (
            "archived:yes",
            FilterError::FlagWithValue("archived".into()),
        ),
        ("-type:task", FilterError::NegatedType),
        ("name:\"open", FilterError::UnclosedQuote),
        ("type:a type:b", FilterError::MultipleTypes),
    ];
    for (input, expected) in cases {
        assert_eq!(parse(input), Err(expected), "input: {input:?}");
    }
}

#[test]
pub(super) fn tag_and_status_parse_but_are_not_supported_yet() {
    assert_eq!(
        parse("tag:urgent").unwrap().check_supported(),
        Err(FilterError::NotAvailable("tag"))
    );
    assert_eq!(
        parse("status=done").unwrap().check_supported(),
        Err(FilterError::NotAvailable("status"))
    );
}

#[test]
pub(super) fn archived_shows_the_bin_and_minus_archived_does_not() {
    assert!(parse("archived").unwrap().shows_bin());
    assert!(parse("name:x archived").unwrap().shows_bin());
    assert!(!parse("-archived").unwrap().shows_bin());
    assert!(!parse("name:x").unwrap().shows_bin());
    assert_eq!(parse("archived").unwrap().check_supported(), Ok(()));
    assert_eq!(parse("-archived").unwrap().check_supported(), Ok(()));
}

#[test]
pub(super) fn the_bin_cannot_be_combined_with_a_type_yet() {
    assert_eq!(
        parse("archived type:task").unwrap().check_supported(),
        Err(FilterError::BinWithType)
    );
    assert_eq!(
        parse("type:task -archived").unwrap().check_supported(),
        Ok(())
    );
}

#[test]
pub(super) fn name_space_and_type_are_supported() {
    assert_eq!(
        parse("name:x space:Work type:task")
            .unwrap()
            .check_supported(),
        Ok(())
    );
    assert_eq!(parse("").unwrap().check_supported(), Ok(()));
}
