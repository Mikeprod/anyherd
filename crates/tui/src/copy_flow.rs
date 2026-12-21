//! The copy of a move (DESIGN.md section 7, step 5): the objects the review's
//! plan moves are copied into the target, and the move log is written as they
//! go. It opens after the step 0 creations, or at once when there were none.
//!
//! Before the count, the screen reads the target for objects that a copy would
//! duplicate: same name and type, not equal. Each such object needs the user's
//! `c` (copy it anyway) or `h` (hold it out). The user types the number of
//! objects to copy and presses Enter. Pure: the reads and the run are `Cmd`s,
//! and their results come back as `Msg`s.
//!
//! The originals are archived only when the user chooses a move (`m`).

mod keys;
mod progress;
mod screen;
mod start;
#[cfg(test)]
mod tests;
mod util;

pub use keys::on_key;
pub use progress::on_finished;
pub use progress::on_progress;
pub use screen::progress_text;
pub use screen::BinReference;
pub use screen::CopyAction;
pub use screen::CopyScreen;
pub use screen::CopyStage;
pub use screen::ObjectNames;
pub use screen::TargetChecks;
pub use start::on_duplicates;
pub use start::open;
use util::*;
