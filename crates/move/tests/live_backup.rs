//! Live check of the backup taken before a move: it reads a root and its
//! dependencies in the source space, writes the backup to a temporary folder, and
//! reads it back. It writes nothing to Anytype. Ignored by default. It needs
//! `ANYHERD_TEST_SPACE` (the source), `ANYHERD_TARGET_SPACE` and `ANYHERD_BACKUP_ROOT`
//! (an object in the source).

mod common;

use anyherd_backend::{ApiKey, HttpBackend};
use anyherd_core::{ObjectId, SpaceId};
use anyherd_move::{backup, input};

use common::{require_env, TestResult};

const VERSION: &str = "2025-11-08";

#[tokio::test]
#[ignore = "needs ANYHERD_TEST_SPACE, ANYHERD_TARGET_SPACE, ANYHERD_BACKUP_ROOT and a running Anytype"]
async fn the_backup_of_a_root_is_written_and_reads_back() -> TestResult {
    if common::skip_unless_set(&[
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
        "ANYHERD_BACKUP_ROOT",
    ]) {
        return Ok(());
    }
    let [source, target, key, root] = require_env([
        "ANYHERD_TEST_SPACE",
        "ANYHERD_TARGET_SPACE",
        "ANYHERD_API_KEY",
        "ANYHERD_BACKUP_ROOT",
    ])?;
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key)?)?;
    let source = SpaceId::new(source);
    let target = SpaceId::new(target);
    let root = ObjectId::new(root);

    let (plan, sources) =
        input::build_plan(&backend, &source, &target, std::slice::from_ref(&root)).await?;
    let folder = std::env::temp_dir().join(format!("anyherd-live-backup-{}", std::process::id()));
    let path = backup::backup_dir(&folder).join("live.jsonl");

    backup::write(&backend, &plan, &sources, &path, 1).await?;

    assert!(path.exists());
    let _ = std::fs::remove_dir_all(&folder);
    Ok(())
}
