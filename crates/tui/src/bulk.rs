//! Property edits: `e` for the highlighted object, `g` for the selection. Pure:
//! the reads and writes are `Cmd`s and their replies are `Msg`s.
//!
//! Flow: pick a property from the list (the ones the targets' types define,
//! or every writable property of the space), type its value, read the current
//! values, show a preview, and write once the typed count matches. Esc cancels
//! until the write starts.

mod access;
mod choose;
mod confirm;
mod open;
mod rows;
#[cfg(test)]
mod tests;
mod value;

#[cfg(test)]
pub use access::highlighted_key;
pub use access::rows_now;
use access::*;
pub use choose::on_key;
pub use confirm::on_written;
use confirm::*;
pub use open::start;
pub use open::Scope;
pub use rows::choice_rows;
pub use rows::objects_word;
pub use rows::Row;
pub use value::on_choices_loaded;
pub use value::on_current_values_loaded;
use value::*;
