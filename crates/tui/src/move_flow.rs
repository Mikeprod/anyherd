//! The move setup before the review: `m` picks a target space, then the selected
//! objects and their links are read until the planner needs nothing more, and
//! then the review opens. Pure: reads are `Cmd`s and their replies are `Msg`s.
//!
//! Links to objects the source space cannot read stop the setup with a notice.
//! Their space is not known from the link alone, and the API route for that is
//! not confirmed (`docs/API-NOTES.md`).

mod setup;
mod start;
#[cfg(test)]
mod tests;
mod types;

pub use setup::fetch_for_review;
pub use setup::is_target_read;
pub use setup::mark_archived;
pub use setup::mark_links;
pub use setup::mark_missing;
pub use setup::on_load_key;
pub use setup::on_nodes_loaded;
pub use setup::on_review_fetched;
pub use setup::on_target_loaded;
pub use setup::on_templates_matched;
pub use start::on_target_key;
pub use start::start;
pub use types::MoveLoad;
pub use types::MoveTarget;
