//! Filter language (`docs/DESIGN.md` section 4). Pure: no IO, no backend types.
//!
//! Terms are separated by whitespace and ANDed together:
//!
//! - `key:value` substring match, `key=value` exact match (case-insensitive)
//! - `-key:value` or `-key=value` negates the term
//! - `archived` and `-archived` are flags; they take no value
//! - a value with spaces is quoted: `name:"road map"`
//!
//! The parser accepts every key in the design. `check_supported` then says
//! which of them the current backend can evaluate; the rest need the API spike.

mod matching;
mod parse;
#[cfg(test)]
mod tests;
mod types;

pub use parse::parse;
pub use types::Filter;
pub use types::FilterError;
pub use types::Key;
pub use types::Op;
pub use types::Term;
