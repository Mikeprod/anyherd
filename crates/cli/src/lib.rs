//! The command-line library: `list`, `move`, `profile` and the first-run pairing.
//! It depends on `anyterm-move`, `anyterm-backend` and `anyterm-core`, and never on
//! `anyterm-tui` (ADR-0035). The binary `anyterm` parses the arguments and wires this
//! library and the TUI together.

pub mod config;
pub mod list;
pub mod move_cmd;
pub mod profile_edit;
pub mod profiles;
pub mod setup;
