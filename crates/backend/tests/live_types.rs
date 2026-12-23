//! Read-only live check of the type comparison. Reads the `task` type in two
//! spaces and compares them. Writes nothing, so it does not need a scratch space,
//! but it does read both spaces it is given.
//!
//! Run only when asked:
//!     cargo test -p anyherd-backend --test live_types -- --ignored --nocapture
//!
//! Needs `ANYHERD_API_KEY`, `ANYHERD_TEST_SPACE` and `ANYHERD_TARGET_SPACE`.
//! Without them the test is skipped if it is unset.

mod common;
use anyherd_backend::{ApiKey, Backend, HttpBackend};
use anyherd_core::schema::{check_type, TypeCheck};
use anyherd_core::SpaceId;
use common::skip_unless_set;

const VERSION: &str = "2025-11-08";

#[tokio::test]
#[ignore = "reads two live spaces; needs a running Anytype"]
async fn task_type_compares_across_the_two_scratch_spaces() {
    if skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
    ]) {
        return;
    }
    let key = std::env::var("ANYHERD_API_KEY").unwrap_or_else(|_| {
        panic!("ANYHERD_API_KEY is unset: load the live environment, see docs/LIVE-TESTS.md")
    });
    let source = std::env::var("ANYHERD_TEST_SPACE").unwrap_or_else(|_| {
        panic!("ANYHERD_TEST_SPACE is unset: load the live environment, see docs/LIVE-TESTS.md")
    });
    let target = std::env::var("ANYHERD_TARGET_SPACE").unwrap_or_else(|_| {
        panic!("ANYHERD_TARGET_SPACE is unset: load the live environment, see docs/LIVE-TESTS.md")
    });
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key).unwrap()).unwrap();

    let source_defs = backend
        .type_property_defs(&SpaceId::new(source), "task")
        .await
        .expect("source task type");
    let target_types = backend
        .types(&SpaceId::new(target.clone()))
        .await
        .expect("target types");
    let target_defs = if target_types.iter().any(|t| t.key == "task") {
        Some(
            backend
                .type_property_defs(&SpaceId::new(target), "task")
                .await
                .expect("target task type"),
        )
    } else {
        None
    };
    let check = check_type(&source_defs, target_defs.as_deref());
    println!("source task properties: {}", source_defs.len());
    println!("check: {check:?}");
    assert!(
        matches!(check, TypeCheck::Same),
        "the two scratch spaces' task types should match, got {check:?}"
    );
}
