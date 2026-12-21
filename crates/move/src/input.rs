//! Reads a move's input from the source space: the plan, and the data the
//! executor copies for each moved object. Reads only. The planner's
//! `needs_fetch` drives the reads, and every dependency is decided Move, which
//! is the suggestion the review offers (DESIGN.md section 7, step 2).

mod plan;
mod source;
#[cfg(test)]
mod tests;

pub use plan::add_members;
pub use plan::build_plan;
pub use plan::links_of;
pub use plan::vias_of;
pub use source::move_node;
pub use source::read_copyable;
pub use source::read_sources;
pub use source::reference_keys;
