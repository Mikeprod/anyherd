use super::*;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

use anyherd_core::plan::Node;
use anyherd_core::SpaceId;

use crate::backup;
use crate::log::FileLog;

/// A fresh folder for one test, with nothing left from an earlier run.
fn folder(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("anyherd-exec-backup-{}-{name}", process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The order `move` uses (DESIGN.md section 8): the backup is written and read
/// back, and only then is the log created and the copy run.
async fn backup_then_copy(
    fake: &Fake,
    plan: &Plan,
    sources: &[Copyable],
    backup_path: &Path,
    log_path: &Path,
) -> Result<(), String> {
    backup::write(fake, plan, sources, backup_path, 7)
        .await
        .map_err(|error| error.to_string())?;
    let mut log = FileLog::create(log_path).map_err(|error| error.to_string())?;
    run(fake, &mut log, plan, &plan.to_move, sources, &[], 7)
        .await
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn file_source(value: &str) -> Copyable {
    Copyable {
        icon: None,
        type_key: "file".into(),
        ..source(value, &[])
    }
}

#[tokio::test]
async fn a_failed_backup_makes_no_create_call_and_no_log() {
    let dir = folder("no-create");
    let fake = Fake::default();
    let sources = [source("a", &[])];
    let plan = plan(&["a"], &[], &[]);
    // A file where the backup folder should be: the backup cannot be written.
    let blocker = dir.join("blocker");
    fs::write(&blocker, b"not a folder").unwrap();
    let backup_path = blocker.join("backup.jsonl");
    let log_path = dir.join("moves").join("log.jsonl");

    let error = backup_then_copy(&fake, &plan, &sources, &backup_path, &log_path)
        .await
        .unwrap_err();

    assert!(error.contains("backup"), "{error}");
    assert!(fake.created().is_empty(), "no copy may be created");
    assert!(!log_path.exists(), "no move log may be started");
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_file_that_cannot_be_downloaded_stops_the_move_before_any_write() {
    let dir = folder("no-download");
    let fake = Fake::default();
    let sources = [file_source("doc")];
    let plan = plan(&["doc"], &[], &[]);
    let backup_path = dir.join("backup.jsonl");
    let log_path = dir.join("moves").join("log.jsonl");

    let result = backup::write(&fake, &plan, &sources, &backup_path, 7).await;

    assert!(matches!(result, Err(backup::BackupError::Download(_))));
    assert!(!backup_path.exists());
    assert!(fake.created().is_empty());
    assert!(!log_path.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_bytes_of_a_file_are_downloaded_and_kept_in_the_backup() {
    let dir = folder("file-bytes");
    let fake = Fake::default();
    let bytes = b"file contents".to_vec();
    fake.state
        .lock()
        .unwrap()
        .files
        .insert(id("doc"), bytes.clone());
    let sources = [file_source("doc")];
    let plan = plan(&["doc"], &[], &[]);
    let backup_path = dir.join("backup.jsonl");

    backup::write(&fake, &plan, &sources, &backup_path, 7)
        .await
        .unwrap();

    let kept = fs::read(dir.join("backup.files").join("0.bin")).unwrap();
    assert_eq!(kept, bytes);
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn the_backup_is_read_back_before_the_log_and_the_copy() {
    let dir = folder("order");
    let fake = Fake::default();
    let sources = [source("a", &[])];
    let plan = plan(&["a"], &[], &[]);
    let backup_path = dir.join("backups").join("backup.jsonl");
    let log_path = dir.join("moves").join("log.jsonl");

    backup_then_copy(&fake, &plan, &sources, &backup_path, &log_path)
        .await
        .unwrap();

    assert!(backup_path.exists());
    assert!(log_path.exists());
    assert_eq!(fake.created(), ["a"]);
    let _ = fs::remove_dir_all(&dir);
}

/// Adds an archived object to the fake's space: a node, its body, and its place in the Bin.
fn archive(fake: &Fake, value: &str, type_key: &str, body: &str) {
    let mut state = fake.state.lock().unwrap();
    state.nodes.insert(
        id(value),
        Node {
            id: id(value),
            space: SpaceId::new("src"),
            name: value.into(),
            type_key: type_key.into(),
            refs: Vec::new(),
        },
    );
    state.bodies.insert(id(value), body.into());
    state.bin.insert(id(value));
}

#[tokio::test]
async fn a_bin_backup_holds_each_archived_object_and_its_file_bytes() {
    let dir = folder("bin-round-trip");
    let fake = Fake::default();
    archive(&fake, "note", "task", "Body line");
    archive(&fake, "doc", "file", "");
    fake.state
        .lock()
        .unwrap()
        .files
        .insert(id("doc"), b"bytes".to_vec());
    let path = dir.join("backups").join("bin.jsonl");
    let ids = [id("note"), id("doc")];
    let src = SpaceId::new("src");

    backup::write_bin(&fake, &src, &ids, &path, 7)
        .await
        .unwrap();

    backup::check(&path, 7, &src, None, &ids).unwrap();
    assert_eq!(
        fs::read(dir.join("backups").join("bin.files").join("1.bin")).unwrap(),
        b"bytes"
    );
    assert!(fake.state.lock().unwrap().deleted.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_bin_backup_names_no_target_so_a_move_check_refuses_it() {
    let dir = folder("bin-no-target");
    let fake = Fake::default();
    archive(&fake, "note", "task", "Body line");
    let path = dir.join("bin.jsonl");
    let ids = [id("note")];

    backup::write_bin(&fake, &SpaceId::new("src"), &ids, &path, 7)
        .await
        .unwrap();

    let moved_to = backup::check(
        &path,
        7,
        &SpaceId::new("src"),
        Some(&SpaceId::new("dst")),
        &ids,
    );
    assert!(moved_to.is_err(), "a Bin backup is not a move's backup");
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn an_archived_object_that_cannot_be_read_stops_the_bin_backup_before_any_write() {
    let dir = folder("bin-no-read");
    let fake = Fake::default();
    archive(&fake, "note", "task", "Body line");
    let path = dir.join("bin.jsonl");

    let result = backup::write_bin(
        &fake,
        &SpaceId::new("src"),
        &[id("note"), id("gone")],
        &path,
        7,
    )
    .await;

    assert!(matches!(result, Err(backup::BackupError::Read(_))));
    assert!(!path.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn an_archived_file_that_cannot_be_downloaded_stops_the_bin_backup() {
    let dir = folder("bin-no-download");
    let fake = Fake::default();
    archive(&fake, "doc", "file", "");
    let path = dir.join("bin.jsonl");

    let result = backup::write_bin(&fake, &SpaceId::new("src"), &[id("doc")], &path, 7).await;

    assert!(matches!(result, Err(backup::BackupError::Download(_))));
    assert!(!path.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[tokio::test]
async fn a_bin_backup_is_never_overwritten() {
    let dir = folder("bin-no-overwrite");
    let fake = Fake::default();
    archive(&fake, "note", "task", "Body line");
    let path = dir.join("bin.jsonl");
    let src = SpaceId::new("src");
    backup::write_bin(&fake, &src, &[id("note")], &path, 7)
        .await
        .unwrap();

    let again = backup::write_bin(&fake, &src, &[id("note")], &path, 7).await;

    assert!(matches!(again, Err(backup::BackupError::Io(_))));
    let _ = fs::remove_dir_all(&dir);
}
