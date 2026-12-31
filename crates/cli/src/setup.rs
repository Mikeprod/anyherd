//! First-run pairing and key storage. This module talks to the terminal, so it
//! lives in the binary. The pure parts (code validation, path choice) are
//! unit-tested here; the HTTP exchange is tested in `anyherd-backend`.

mod key_file;
mod pairing;
mod permission_file;
#[cfg(test)]
mod tests;

pub use key_file::key_path;
pub use key_file::load_key;
pub use key_file::load_saved_key;
pub use key_file::save_key;
use key_file::*;
pub use pairing::pair_and_save;
pub use permission_file::{permission_path, saved_permission};
