use super::*;

mod copy_screen_tests;
mod review_tests;
mod template_picker_tests;

pub(super) fn on_key_copy(state: &mut AppState, code: crossterm::event::KeyCode) {
    crate::copy_flow::on_key(
        state,
        crossterm::event::KeyEvent::new(code, crossterm::event::KeyModifiers::NONE),
    );
}
