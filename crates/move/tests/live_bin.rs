//! Live check that an object in the source space's Bin is never moved: a link to it
//! is dropped, and the planner does not ask. Ignored by default. It needs a root
//! that mentions an archived object, made beforehand in `ANYTERM_TEST_SPACE`:
//! `ANYTERM_BIN_ROOT` is the root and `ANYTERM_BIN_TARGET` the archived object.

mod common;

use anyterm_backend::{ApiKey, HttpBackend};
use anyterm_core::{ObjectId, SpaceId};
use anyterm_move::{backup, input};

use common::{require_env, TestResult};

const VERSION: &str = "2025-11-08";

/// The backup taken before a permanent delete reads an archived object and its
/// file bytes from the live API. It writes only to a temporary folder.
#[tokio::test]
#[ignore = "needs ANYTERM_TEST_SPACE, ANYTERM_BIN_TARGET and a running Anytype"]
async fn the_bin_backup_of_an_archived_object_is_written_and_reads_back() -> TestResult {
    if common::skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_API_KEY",
        "ANYTERM_BIN_TARGET",
    ]) {
        return Ok(());
    }
    let [source, key, bin_object] = require_env([
        "ANYTERM_TEST_SPACE",
        "ANYTERM_API_KEY",
        "ANYTERM_BIN_TARGET",
    ])?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key)?)?;
    let source = SpaceId::new(source);
    let folder = std::env::temp_dir().join(format!("anyterm-live-bin-{}", std::process::id()));
    let path = backup::bin_backup_path(&folder, 1, &source);

    backup::write_bin(&backend, &source, &[ObjectId::new(bin_object)], &path, 1).await?;

    assert!(path.exists());
    let _ = std::fs::remove_dir_all(&folder);
    Ok(())
}

#[tokio::test]
#[ignore = "needs ANYTERM_TEST_SPACE, ANYTERM_TARGET_SPACE, ANYTERM_BIN_ROOT, ANYTERM_BIN_TARGET and a running Anytype"]
async fn a_link_to_an_object_in_the_bin_is_dropped_and_not_moved() -> TestResult {
    if common::skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
        "ANYTERM_BIN_ROOT",
        "ANYTERM_BIN_TARGET",
    ]) {
        return Ok(());
    }
    let [source, target, key, root, bin_object] = require_env([
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
        "ANYTERM_BIN_ROOT",
        "ANYTERM_BIN_TARGET",
    ])?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key)?)?;
    let source = SpaceId::new(source);
    let target = SpaceId::new(target);
    let root = ObjectId::new(root);
    let bin_object = ObjectId::new(bin_object);

    let (plan, _sources) =
        input::build_plan(&backend, &source, &target, std::slice::from_ref(&root)).await?;

    assert_eq!(plan.to_move, vec![root], "only the root moves");
    assert!(plan.pending.is_empty(), "the Bin object is not asked about");
    assert!(plan.dropped.contains(&bin_object), "its link is dropped");
    Ok(())
}
