//! Step 0 of a move (DESIGN.md section 7): the types and properties the target
//! needs before any copy. Enter in the review opens it. Each creation is listed,
//! and the user types its key, in the order the creations run, to approve them.
//! Pure: the reads
//! and writes are `Cmd`s, and their replies come back as `Msg`s.
//!
//! A type that cannot be created (a format clash, or a select property with no
//! options) is held out: its objects are not copied, and the approval lists them.
//! Changing that type in the target is phase two, not built.

mod flow;
mod held;
mod keys;
#[cfg(test)]
mod tests;
mod types;

pub use flow::on_applied;
pub use flow::on_loaded;
pub use flow::open;
pub use held::creation_count;
pub use held::creation_names;
pub use held::describe_refusal;
pub use held::held_objects;
use held::*;
pub use keys::on_key;
pub use types::Held;
pub use types::SchemaScreen;
pub use types::Stage;
pub use types::TypeSteps;
