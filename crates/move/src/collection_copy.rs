//! Copies of collections (DESIGN.md section 7, step 5).
//!
//! A collection is copied after every other moved object, so each of its items
//! already has its copy when the collection is created. The API refuses an item
//! id that does not resolve in the target (`docs/API-NOTES.md`).
//!
//! The copy holds the same items in the same order. An item the move copied is
//! replaced by its copy. An item already in the target keeps its id. An item the
//! plan drops is left out of the copy, and the source collection keeps it.

mod checking;
mod copying;
#[cfg(test)]
mod tests;

use checking::target_items;
pub use checking::verify;
pub use copying::create_copy;
use copying::member_target;
