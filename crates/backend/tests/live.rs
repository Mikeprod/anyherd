//! Live, read-only check against a running Anytype instance.
//!
//! Run only when asked:
//!     cargo test -p anyterm-backend -- --ignored
//!
//! Needs `ANYTERM_API_KEY` and `ANYTERM_TEST_SPACE` (a scratch space). Without
//! them the test is skipped if it is unset. It reads from that one space and
//! writes nothing (CLAUDE.md rule 1).

mod common;
use anyterm_backend::{ApiKey, Backend, HttpBackend};
use anyterm_core::SpaceId;
use common::skip_unless_set;

#[tokio::test]
#[ignore = "needs a running Anytype and ANYTERM_TEST_SPACE"]
async fn lists_objects_of_the_scratch_space_only() {
    if skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return;
    }
    let space = std::env::var("ANYTERM_TEST_SPACE").unwrap_or_else(|_| {
        panic!("ANYTERM_TEST_SPACE is unset: load the live environment, see docs/LIVE-TESTS.md")
    });
    let key = std::env::var("ANYTERM_API_KEY").unwrap_or_else(|_| {
        panic!("ANYTERM_API_KEY is unset: load the live environment, see docs/LIVE-TESTS.md")
    });
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());

    let backend = HttpBackend::new(&url, "2025-11-08", &ApiKey::new(key).unwrap()).unwrap();
    let scratch = SpaceId::new(space.clone());
    let objects = backend.objects(&scratch, None).await.unwrap();

    assert!(objects.iter().all(|object| object.space.as_str() == space));
}
