use super::*;

use crate::auth::ApiKey;

mod access_tests;
mod catalog_tests;
mod client_tests;
mod collection_tests;
mod file_tests;
mod rate_tests;
mod read_tests;
mod write_tests;

/// A client pointed at a local test server, with a known key.
fn backend_for(base: &str) -> HttpBackend {
    let key = ApiKey::new("test-key").unwrap();
    HttpBackend::new(base, "2025-11-08", &key).unwrap()
}
