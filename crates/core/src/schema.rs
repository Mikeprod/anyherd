//! Type comparison for a move (DESIGN.md section 7, step 0). Pure: the caller
//! reads both types and passes their property definitions in.
//!
//! The result says what the move needs before any copy: nothing, a type to
//! create (ask first), properties to create (ask first), or a conflict that
//! waits for a second phase because the formats disagree.
mod builtin;
mod check;
mod steps;
#[cfg(test)]
mod tests;
mod types;

pub use builtin::align_built_in_keys;
pub use builtin::map_built_in_keys;
pub use check::check_type;
pub use check::TypeCheck;
pub use steps::creation_steps;
pub use steps::order_steps;
pub use steps::with_plural_name;
pub use types::PropertyDef;
pub use types::SchemaError;
pub use types::SchemaStep;
