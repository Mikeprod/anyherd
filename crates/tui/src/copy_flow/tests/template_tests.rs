use super::*;

use anyherd_core::ObjectId;

use crate::update::Cmd;

fn state_with_conflict() -> AppState {
    super::state_checked_with(TargetChecks {
        duplicates: vec![],
        reused_files: vec![],
        templates: vec![super::template_conflict("t", "Weekly")],
        defaults: vec![],
    })
}

#[test]
pub(super) fn enter_and_the_count_are_refused_until_the_template_is_answered() {
    let mut state = state_with_conflict();
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty());
    let screen = state.copy.as_ref().unwrap();
    let CopyStage::Ready { typed, error, .. } = &screen.stage else {
        panic!("the screen is ready");
    };
    assert_eq!(typed, "", "digits are not typed while a template waits");
    assert!(error
        .as_deref()
        .unwrap()
        .contains("Answer the template first"));
}

#[test]
pub(super) fn m_copies_the_template_as_new_and_the_run_confirms_it() {
    let mut state = state_with_conflict();
    on_key(&mut state, press(KeyCode::Char('m')));
    assert_eq!(state.copy.as_ref().unwrap().as_new, [ObjectId::new("t")]);
    on_key(&mut state, press(KeyCode::Char('m')));
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::RunCopy { confirmed, .. } = &cmds[0] else {
        panic!("the copy starts, got {cmds:?}");
    };
    assert_eq!(confirmed, &[ObjectId::new("t")]);
}

#[test]
pub(super) fn d_holds_the_template_out_and_checks_the_target_again() {
    let mut state = state_with_conflict();
    let cmds = on_key(&mut state, press(KeyCode::Char('d')));
    assert!(matches!(cmds[0], Cmd::FindDuplicates { .. }));
    let screen = state.copy.as_ref().unwrap();
    assert!(screen.held.iter().any(|held| held.id == ObjectId::new("t")));
    assert!(
        screen.templates.is_empty(),
        "the check runs again with the template held"
    );
}

#[test]
pub(super) fn the_move_keys_work_once_every_template_is_answered() {
    let mut state = state_with_conflict();
    on_key(&mut state, press(KeyCode::Char('m')));
    on_key(&mut state, press(KeyCode::Char('k')));
    assert_eq!(state.copy.as_ref().unwrap().action, Some(CopyAction::Copy));
}
