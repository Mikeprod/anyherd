use super::*;

use crossterm::event::KeyCode;

#[test]
pub(super) fn slash_opens_the_bar_with_the_applied_text() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('/')));
    assert_eq!(state.filter_draft.as_deref(), Some(""));
}

#[test]
pub(super) fn enter_applies_a_name_filter_without_a_request() {
    let mut state = with_objects();
    let cmds = apply_filter(&mut state, "name:road");
    assert!(cmds.is_empty(), "name terms are local");
    assert_eq!(state.filter_text, "name:road");
    assert_eq!(state.filter_draft, None);
    assert_eq!(state.filter_error, None);
}

#[test]
pub(super) fn keys_go_to_the_bar_while_it_is_open() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('/')));
    update(&mut state, press(KeyCode::Char('q')));
    update(&mut state, press(KeyCode::Char('j')));
    assert!(!state.quit);
    assert_eq!(state.selected_object, 0);
    assert_eq!(state.filter_draft.as_deref(), Some("qj"));
}

#[test]
pub(super) fn backspace_edits_the_draft() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('/')));
    type_text(&mut state, "abc");
    update(&mut state, press(KeyCode::Backspace));
    assert_eq!(state.filter_draft.as_deref(), Some("ab"));
}

#[test]
pub(super) fn esc_discards_the_draft_and_keeps_the_applied_filter() {
    let mut state = with_objects();
    apply_filter(&mut state, "name:road");
    update(&mut state, press(KeyCode::Char('/')));
    type_text(&mut state, "xyz");
    update(&mut state, press(KeyCode::Esc));
    assert_eq!(state.filter_draft, None);
    assert_eq!(state.filter_text, "name:road");
}

#[test]
pub(super) fn a_rejected_draft_stays_open_with_the_error() {
    let mut state = with_objects();
    update(&mut state, press(KeyCode::Char('/')));
    type_text(&mut state, "foo:x");
    let cmds = update(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty());
    assert_eq!(state.filter_draft.as_deref(), Some("foo:x"));
    assert!(state
        .filter_error
        .as_deref()
        .unwrap()
        .contains("unknown key `foo`"));
    assert_eq!(state.filter_text, "", "applied filter unchanged");
}

#[test]
pub(super) fn terms_the_backend_cannot_evaluate_are_rejected_in_the_bar() {
    let mut state = with_objects();
    apply_filter(&mut state, "tag:urgent");
    assert!(state.filter_error.as_deref().unwrap().contains("`tag`"));
    assert_eq!(state.filter_text, "");
}

#[test]
pub(super) fn name_filter_hides_objects_that_do_not_match() {
    let mut state = with_objects();
    apply_filter(&mut state, "name:road");
    assert_eq!(visible_names(&state), ["Roadmap"]);
    assert_eq!(
        state.selected_object().map(|o| o.name.as_str()),
        Some("Roadmap")
    );
}

#[test]
pub(super) fn a_filter_that_moves_the_selection_requests_its_detail() {
    let mut state = with_objects();
    let cmds = apply_filter(&mut state, "name:groc");
    assert!(
        matches!(cmds.as_slice(), [Cmd::DelayDetail { .. }]),
        "the new highlight waits for its detail delay, got {cmds:?}"
    );
    assert_eq!(
        cmds,
        vec![Cmd::DelayDetail {
            request: state.detail_request,
            delay: crate::update::detail::DETAIL_DELAY,
        }]
    );
}
