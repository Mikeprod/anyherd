use super::*;

use anyherd_move::DefaultDecision;

use crate::update::Cmd;

fn state_with_default() -> AppState {
    super::state_checked_with(TargetChecks {
        duplicates: vec![],
        reused_files: vec![],
        templates: vec![],
        defaults: vec![super::default_conflict("t", "Weekly")],
    })
}

#[test]
pub(super) fn enter_and_the_count_are_refused_until_the_default_is_answered() {
    let mut state = state_with_default();
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    assert!(cmds.is_empty());
    let screen = state.copy.as_ref().unwrap();
    let CopyStage::Ready { typed, error, .. } = &screen.stage else {
        panic!("the screen is ready");
    };
    assert_eq!(typed, "", "digits are not typed while a default waits");
    assert!(error
        .as_deref()
        .unwrap()
        .contains("Answer the default first"));
}

#[test]
pub(super) fn y_makes_the_copy_the_default_and_the_run_says_so() {
    let mut state = state_with_default();
    on_key(&mut state, press(KeyCode::Char('y')));
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::RunCopy { defaults, .. } = &cmds[0] else {
        panic!("the copy starts, got {cmds:?}");
    };
    assert_eq!(
        defaults,
        &vec![DefaultDecision {
            source: ObjectId::new("t"),
            current: ObjectId::new("d-old"),
            replace: true,
        }]
    );
}

#[test]
pub(super) fn n_keeps_the_target_default_and_the_run_says_so() {
    let mut state = state_with_default();
    on_key(&mut state, press(KeyCode::Char('n')));
    on_key(&mut state, press(KeyCode::Char('k')));
    type_text(&mut state, "1");
    let cmds = on_key(&mut state, press(KeyCode::Enter));
    let Cmd::RunCopy { defaults, .. } = &cmds[0] else {
        panic!("the copy starts, got {cmds:?}");
    };
    assert_eq!(defaults.len(), 1);
    assert!(!defaults[0].replace);
}
