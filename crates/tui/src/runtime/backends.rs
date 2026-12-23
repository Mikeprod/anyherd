//! The backend of each profile, and the commands that run on the active one. A
//! command counts as in flight from its spawn until its result is sent, so a switch
//! can tell that nothing is still running on the profile it leaves.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use anyherd_backend::Backend;
use tokio::sync::mpsc::UnboundedSender;

use super::perform;
use crate::update::{Cmd, Msg};

pub(super) struct Backends<B> {
    /// One entry per profile, in `AppState::profiles` order. `None` means no key.
    list: Vec<Option<Arc<B>>>,
    active: usize,
    in_flight: Arc<AtomicUsize>,
}

impl<B: Backend + 'static> Backends<B> {
    pub(super) fn new(list: Vec<Option<Arc<B>>>, active: usize) -> Self {
        Self {
            list,
            active,
            in_flight: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub(super) fn has_backend(&self, index: usize) -> bool {
        self.list.get(index).is_some_and(Option::is_some)
    }

    /// True while any command started on the active profile has not sent its result.
    pub(super) fn is_busy(&self) -> bool {
        self.in_flight.load(Ordering::SeqCst) > 0
    }

    pub(super) fn switch_to(&mut self, index: usize) {
        self.active = index;
    }

    /// Runs `cmd` on the active profile's backend. Nothing runs without one.
    pub(super) fn spawn(&self, cmd: Cmd, tx: &UnboundedSender<Msg>) {
        let Some(backend) = self.list.get(self.active).and_then(|slot| slot.clone()) else {
            return;
        };
        self.in_flight.fetch_add(1, Ordering::SeqCst);
        let in_flight = Arc::clone(&self.in_flight);
        let tx = tx.clone();
        tokio::spawn(async move {
            let msg = perform(cmd, &*backend, &tx).await;
            // The receiver is gone only when the app is shutting down.
            let _ = tx.send(msg);
            in_flight.fetch_sub(1, Ordering::SeqCst);
        });
    }
}
