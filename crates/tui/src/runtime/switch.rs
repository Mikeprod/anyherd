//! Performs a profile switch the picker asked for. It is refused while a command
//! runs on the current profile. Results still queued from that profile are dropped,
//! so none of them reaches the new profile's screen. Keys and clicks are kept.

use anyterm_backend::Backend;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::backends::Backends;
use crate::state::AppState;
use crate::update::{update, Msg};

pub(super) fn switch<B: Backend + 'static>(
    state: &mut AppState,
    backends: &mut Backends<B>,
    index: usize,
    tx: &UnboundedSender<Msg>,
    rx: &mut UnboundedReceiver<Msg>,
) {
    if backends.is_busy() {
        state.notice = Some(
            "a load or a move is still running. Wait for it to finish, then switch".to_owned(),
        );
        return;
    }
    if !backends.has_backend(index) {
        state.notice = Some("no saved API key for that profile".to_owned());
        return;
    }
    let kept = drop_stale_results(rx);
    backends.switch_to(index);
    for cmd in update(state, Msg::ProfileSwitched(index)) {
        backends.spawn(cmd, tx);
    }
    for msg in kept {
        // The receiver is still open here, so the send cannot fail.
        let _ = tx.send(msg);
    }
}

/// Takes every queued message. Results of the old profile are dropped. A key or a
/// click is kept, in its order, to be handled after the switch.
fn drop_stale_results(rx: &mut UnboundedReceiver<Msg>) -> Vec<Msg> {
    let mut kept = Vec::new();
    while let Ok(msg) = rx.try_recv() {
        if matches!(msg, Msg::Key(_) | Msg::Click { .. }) {
            kept.push(msg);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent};
    use tokio::sync::mpsc;

    #[test]
    fn a_result_of_the_old_profile_is_dropped_and_keys_are_kept_in_order() {
        let (tx, mut rx) = mpsc::unbounded_channel::<Msg>();
        tx.send(Msg::SpacesLoaded(Ok(Vec::new()))).unwrap();
        tx.send(Msg::Key(KeyEvent::from(KeyCode::Char('j'))))
            .unwrap();
        tx.send(Msg::SpacesLoaded(Ok(Vec::new()))).unwrap();
        tx.send(Msg::Key(KeyEvent::from(KeyCode::Char('k'))))
            .unwrap();

        let kept = drop_stale_results(&mut rx);

        assert_eq!(kept.len(), 2);
        assert!(matches!(&kept[0], Msg::Key(key) if key.code == KeyCode::Char('j')));
        assert!(matches!(&kept[1], Msg::Key(key) if key.code == KeyCode::Char('k')));
        assert!(rx.try_recv().is_err(), "nothing is left queued");
    }
}
