use std::time::Duration;

use anyherd_backend::Backend;

use crossterm::event::{self, Event, MouseButton, MouseEventKind};

use ratatui::DefaultTerminal;

use tokio::sync::mpsc::{self, UnboundedSender};

use super::backends::Backends;
use super::switch::switch;
use super::TuiError;

use crate::render::render;

use crate::state::AppState;

use crate::update::{update, Msg};

pub(super) async fn event_loop<B: Backend + 'static>(
    terminal: &mut DefaultTerminal,
    state: &mut AppState,
    backends: &mut Backends<B>,
    tx: &UnboundedSender<Msg>,
    rx: &mut mpsc::UnboundedReceiver<Msg>,
) -> Result<(), TuiError> {
    for cmd in update(state, Msg::Init) {
        backends.spawn(cmd, tx);
    }
    loop {
        terminal.draw(|frame| render(frame, state))?;
        let Some(msg) = rx.recv().await else {
            break;
        };
        if let Msg::Click { column, row } = msg {
            on_click(terminal, state, column, row)?;
            continue;
        }
        let size = terminal.size()?;
        state.screen = ratatui::layout::Rect::new(0, 0, size.width, size.height);
        for cmd in update(state, msg) {
            backends.spawn(cmd, tx);
        }
        if let Some(index) = state.profile_request.take() {
            switch(state, backends, index, tx, rx);
        }
        if state.quit {
            break;
        }
    }
    Ok(())
}

/// A click on the move log's path or the backup's path, on the status bar, opens that
/// file. Any other click does nothing.
pub(super) fn on_click(
    terminal: &DefaultTerminal,
    state: &mut AppState,
    column: u16,
    row: u16,
) -> Result<(), TuiError> {
    let size = terminal.size()?;
    let screen = ratatui::layout::Rect::new(0, 0, size.width, size.height);
    let Some(path) = crate::render::clicked_path(state, screen, column, row) else {
        return Ok(());
    };
    if let Err(error) = open_file(&path) {
        state.notice = Some(format!("could not open {path}: {error}"));
    }
    Ok(())
}

/// Opens a file with the system's default application, without a shell, so the
/// path is passed as one argument.
pub(super) fn open_file(path: &str) -> std::io::Result<()> {
    #[cfg(windows)]
    let mut command = {
        let mut command = std::process::Command::new("rundll32");
        command.arg("url.dll,FileProtocolHandler");
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command.arg(path).spawn().map(|_| ())
}

/// Reads terminal events on a plain thread, because crossterm's reader blocks.
pub(super) fn spawn_input_reader(tx: UnboundedSender<Msg>) {
    std::thread::spawn(move || loop {
        match event::poll(Duration::from_millis(200)) {
            Ok(true) => match event::read() {
                Ok(Event::Key(key)) => {
                    if tx.send(Msg::Key(key)).is_err() {
                        break;
                    }
                }
                Ok(Event::Mouse(mouse)) => {
                    if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                        let click = Msg::Click {
                            column: mouse.column,
                            row: mouse.row,
                        };
                        if tx.send(click).is_err() {
                            break;
                        }
                    }
                }
                Ok(_) => {}
                Err(_) => break,
            },
            Ok(false) => {
                if tx.is_closed() {
                    break;
                }
            }
            Err(_) => break,
        }
    });
}
