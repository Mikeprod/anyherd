//! The command-line library: `list`, `move`, `profile` and the first-run pairing.
//! It depends on `anyherd-move`, `anyherd-backend` and `anyherd-core`, and never on
//! `anyherd-tui` (ADR-0035). The binary `anyherd` parses the arguments and wires this
//! library and the TUI together.

pub mod config;
pub mod list;
pub mod move_cmd;
pub mod profile_edit;
pub mod profiles;
pub mod setup;
