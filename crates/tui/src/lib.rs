//! Terminal UI. Depends on `anyherd-backend` and `anyherd-core`; never the reverse.
//!
//! Elm-style: `update` is pure and returns `Cmd`s, `render` is pure, and
//! `runtime` performs the side effects and feeds results back as `Msg`s.

mod access_flow;
mod bin_flow;
mod bulk;
mod copy_flow;
mod diff;
mod log_flow;
mod markdown;
mod move_flow;
mod profile_flow;
mod render;
mod review;
mod runtime;
mod schema_flow;
mod state;
mod update;

pub use render::render;
pub use review::{Counts, Review, Row as ReviewRow};
pub use runtime::{run, ProfileBackend, TuiError};
pub use state::{AppState, BulkEdit, BulkStage, Load, Pane};
pub use update::{update, Cmd, Msg};
