use anyherd_core::{ObjectId, PropertyValue};

use anyherd_move::{TemplateConflict, ValueDiff};

use crate::render::copy_view::template_lines;

fn text_of(lines: &[ratatui::text::Line<'static>]) -> Vec<String> {
    lines
        .iter()
        .map(|line| {
            line.spans
                .iter()
                .map(|span| span.content.as_ref())
                .collect()
        })
        .collect()
}

fn conflict() -> TemplateConflict {
    TemplateConflict {
        source: ObjectId::new("t"),
        name: "Weekly".into(),
        type_key: "task".into(),
        moved: "Agenda\nSame".into(),
        there: "Other\nSame".into(),
        values: vec![ValueDiff {
            key: "done".into(),
            moved: PropertyValue::Checkbox(true),
            there: Some(PropertyValue::Checkbox(false)),
        }],
    }
}

#[test]
pub(super) fn the_picker_shows_the_body_and_value_differences_and_its_keys() {
    let text = text_of(&template_lines(&[conflict()], &[]));
    assert!(
        text[0].contains("\"Weekly\"") && text[0].contains("other content"),
        "{text:?}"
    );
    assert!(text.iter().any(|line| line == "  + Agenda"), "{text:?}");
    assert!(text.iter().any(|line| line == "  - Other"), "{text:?}");
    assert!(
        text.iter()
            .any(|line| line.contains("done: moved true, there false")),
        "{text:?}"
    );
    assert!(
        text.last()
            .unwrap()
            .starts_with("m copies the source template"),
        "{text:?}"
    );
}

#[test]
pub(super) fn an_answered_template_is_said_to_be_copied_as_new() {
    let text = text_of(&template_lines(&[conflict()], &[ObjectId::new("t")]));
    assert_eq!(text, ["Template \"Weekly\": copied as a new one (m)."]);
}

fn default_conflict() -> anyherd_move::DefaultConflict {
    anyherd_move::DefaultConflict {
        source: ObjectId::new("t"),
        name: "Weekly".into(),
        type_key: "task".into(),
        current: ObjectId::new("d-old"),
        current_name: "Old".into(),
    }
}

#[test]
pub(super) fn the_default_dialog_names_both_templates_and_both_answers_in_full() {
    let long = "A very long template name that the copy screen used to cut off at its edge";
    let mut conflict = default_conflict();
    conflict.name = long.into();
    let text = text_of(&super::super::super::copy_view::default_dialog_lines(
        &conflict, 1,
    ));
    let whole = text.join(" ");
    assert!(whole.contains(&format!("{long:?}")), "{text:?}");
    assert!(whole.contains("\"Old\""), "{text:?}");
    assert!(
        whole.contains("y  makes") && whole.contains("n  keeps"),
        "{text:?}"
    );
    assert!(!whole.contains("..."), "the text is not cut: {text:?}");
}

#[test]
pub(super) fn the_copy_screen_list_does_not_repeat_a_pending_default_question() {
    let text = text_of(&super::super::super::copy_view::default_lines(
        &[default_conflict()],
        &[],
    ));
    assert!(text.is_empty(), "{text:?}");
}

#[test]
pub(super) fn the_default_dialog_says_how_many_more_follow() {
    let text = text_of(&super::super::super::copy_view::default_dialog_lines(
        &default_conflict(),
        3,
    ));
    assert!(
        text.iter().any(|line| line.contains("2 more defaults")),
        "{text:?}"
    );
}

#[test]
pub(super) fn an_answered_default_says_what_happens() {
    let answers = [anyherd_move::DefaultDecision {
        source: ObjectId::new("t"),
        current: ObjectId::new("d-old"),
        replace: false,
    }];
    let text = text_of(&super::super::super::copy_view::default_lines(
        &[default_conflict()],
        &answers,
    ));
    assert_eq!(text, ["Default task: the target keeps \"Old\" (n)."]);
}
