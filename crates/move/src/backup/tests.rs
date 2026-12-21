use super::*;

use std::env;
use std::process;

use anyterm_core::mention::Mention;

fn id(value: &str) -> ObjectId {
    ObjectId::new(value)
}

fn space(value: &str) -> SpaceId {
    SpaceId::new(value)
}

/// A fresh folder for one test, with nothing left from an earlier run.
fn folder(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("anyterm-backup-{}-{name}", process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn task(value: &str) -> Copyable {
    Copyable {
        icon: None,
        id: id(value),
        type_key: "task".into(),
        name: format!("task {value}"),
        markdown: "Body line".into(),
        blocks: Vec::new(),
        scalars: BTreeMap::new(),
        references: BTreeMap::new(),
        body_links: Vec::new(),
        mentions: Vec::new(),
        members: Vec::new(),
        template: None,
    }
}

fn file(value: &str) -> Copyable {
    Copyable {
        icon: None,
        type_key: "file".into(),
        ..task(value)
    }
}

/// A task with every kind of data the copy carries.
fn full_task() -> Copyable {
    let mut scalars = BTreeMap::new();
    scalars.insert("title".to_owned(), PropertyValue::Text("Plan".into()));
    scalars.insert("hours".to_owned(), PropertyValue::Number(2.5));
    scalars.insert("done".to_owned(), PropertyValue::Checkbox(true));
    scalars.insert("tag".to_owned(), PropertyValue::Other("select: x".into()));
    let mut references = BTreeMap::new();
    references.insert("linked".to_owned(), vec![id("ref-1"), id("ref-2")]);
    Copyable {
        icon: None,
        scalars,
        references,
        body_links: vec![id("link-1")],
        mentions: vec![Mention {
            object: id("mention-1"),
            text: "Ana".into(),
        }],
        members: vec![id("member-1")],
        template: None,
        ..task("full")
    }
}

fn expected(ids: &[&str]) -> Vec<ObjectId> {
    ids.iter().map(|value| id(value)).collect()
}

/// Writes a backup of `entries` to `dir/backup.jsonl` and returns its path.
fn written(dir: &Path, entries: &[Entry]) -> PathBuf {
    let path = dir.join("backup.jsonl");
    write_entries(&path, 42, &space("src"), Some(&space("dst")), entries).unwrap();
    path
}

fn lines_of(path: &Path) -> Vec<Line> {
    parse_lines(path, &fs::read_to_string(path).unwrap()).unwrap()
}

/// Rewrites the backup file with `edit` applied to its lines.
fn rewrite(path: &Path, edit: impl FnOnce(&mut Vec<String>)) {
    let text = fs::read_to_string(path).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    edit(&mut lines);
    fs::write(path, lines.join("\n") + "\n").unwrap();
}

fn expect_check_error(path: &Path, ids: &[&str]) -> String {
    match check(path, 42, &space("src"), Some(&space("dst")), &expected(ids)) {
        Err(BackupError::Check { reason, .. }) => reason,
        other => panic!("expected a check failure, got {other:?}"),
    }
}

#[test]
fn a_backup_round_trips_through_the_file() {
    let dir = folder("round-trip");
    let task = full_task();
    let bytes = vec![1u8, 2, 3, 4, 5];
    let file = file("doc");
    let entries = [
        Entry {
            source: &task,
            bytes: None,
        },
        Entry {
            source: &file,
            bytes: Some(bytes.clone()),
        },
    ];
    let path = written(&dir, &entries);

    check(
        &path,
        42,
        &space("src"),
        Some(&space("dst")),
        &expected(&["full", "doc"]),
    )
    .unwrap();

    let lines = lines_of(&path);
    assert_eq!(
        lines.first(),
        Some(&Line::Header {
            version: VERSION,
            started: 42,
            source: "src".into(),
            target: Some("dst".into()),
            objects: 2,
        })
    );
    assert_eq!(lines.last(), Some(&Line::End { objects: 2 }));
    assert_eq!(lines[1], Line::Object(object_line(0, &task, None)));
    let Line::Object(file_line) = &lines[2] else {
        panic!("the second record is an object");
    };
    assert_eq!(
        file_line.file,
        Some(FileLine {
            path: "backup.files/1.bin".into(),
            bytes: 5,
        })
    );
    assert_eq!(
        fs::read(dir.join("backup.files").join("1.bin")).unwrap(),
        bytes
    );
}

#[test]
fn the_bytes_of_a_file_object_are_kept_as_they_were() {
    let dir = folder("file-bytes");
    let file = file("doc");
    let bytes: Vec<u8> = (0..=255).collect();
    let path = written(
        &dir,
        &[Entry {
            source: &file,
            bytes: Some(bytes.clone()),
        }],
    );
    check(
        &path,
        42,
        &space("src"),
        Some(&space("dst")),
        &expected(&["doc"]),
    )
    .unwrap();
    assert_eq!(
        fs::read(dir.join("backup.files").join("0.bin")).unwrap(),
        bytes
    );
}

#[test]
fn scalars_convert_to_the_file_and_back() {
    let values = [
        PropertyValue::Text("text".into()),
        PropertyValue::Number(-1.25),
        PropertyValue::Checkbox(false),
        PropertyValue::Other("select".into()),
    ];
    for value in values {
        assert_eq!(PropertyValue::from(&Scalar::from(&value)), value);
    }
}

#[test]
fn a_missing_end_fails_the_check() {
    let dir = folder("missing-end");
    let task = task("a");
    let path = written(
        &dir,
        &[Entry {
            source: &task,
            bytes: None,
        }],
    );
    rewrite(&path, |lines| {
        lines.pop();
    });
    assert_eq!(
        expect_check_error(&path, &["a"]),
        "the end record is missing"
    );
}

#[test]
fn a_missing_object_fails_the_check() {
    let dir = folder("missing-object");
    let (a, b) = (task("a"), task("b"));
    let path = written(
        &dir,
        &[
            Entry {
                source: &a,
                bytes: None,
            },
            Entry {
                source: &b,
                bytes: None,
            },
        ],
    );
    rewrite(&path, |lines| {
        lines.remove(1);
    });
    let reason = expect_check_error(&path, &["a", "b"]);
    assert!(reason.contains("1 object records were written"), "{reason}");
}

#[test]
fn a_header_count_that_differs_from_the_move_fails_the_check() {
    let dir = folder("wrong-count");
    let a = task("a");
    let path = written(
        &dir,
        &[Entry {
            source: &a,
            bytes: None,
        }],
    );
    rewrite(&path, |lines| {
        lines[0] = lines[0].replace("\"objects\":1", "\"objects\":2");
    });
    let reason = expect_check_error(&path, &["a"]);
    assert!(reason.contains("the header says 2 objects"), "{reason}");
}

#[test]
fn an_object_out_of_plan_order_fails_the_check() {
    let dir = folder("wrong-order");
    let (a, b) = (task("a"), task("b"));
    let path = written(
        &dir,
        &[
            Entry {
                source: &a,
                bytes: None,
            },
            Entry {
                source: &b,
                bytes: None,
            },
        ],
    );
    rewrite(&path, |lines| lines.swap(1, 2));
    let reason = expect_check_error(&path, &["a", "b"]);
    assert!(reason.contains("object 0 is b"), "{reason}");
}

#[test]
fn an_id_the_move_does_not_expect_fails_the_check() {
    let dir = folder("wrong-id");
    let (a, b) = (task("a"), task("b"));
    let path = written(
        &dir,
        &[
            Entry {
                source: &a,
                bytes: None,
            },
            Entry {
                source: &b,
                bytes: None,
            },
        ],
    );
    let reason = expect_check_error(&path, &["b", "a"]);
    assert!(reason.contains("object 0 is a"), "{reason}");
}

#[test]
fn a_file_of_the_wrong_size_fails_the_check() {
    let dir = folder("wrong-size");
    let file = file("doc");
    let path = written(
        &dir,
        &[Entry {
            source: &file,
            bytes: Some(vec![9u8; 5]),
        }],
    );
    fs::write(dir.join("backup.files").join("0.bin"), [9u8; 3]).unwrap();
    let reason = expect_check_error(&path, &["doc"]);
    assert!(
        reason.contains("has 3 bytes, the record says 5"),
        "{reason}"
    );
}

#[test]
fn a_missing_file_fails_the_check() {
    let dir = folder("missing-file");
    let file = file("doc");
    let path = written(
        &dir,
        &[Entry {
            source: &file,
            bytes: Some(vec![1u8]),
        }],
    );
    fs::remove_file(dir.join("backup.files").join("0.bin")).unwrap();
    let reason = expect_check_error(&path, &["doc"]);
    assert!(reason.contains("is missing"), "{reason}");
}

#[test]
fn a_line_that_is_not_a_record_fails_the_check() {
    let dir = folder("bad-line");
    let a = task("a");
    let path = written(
        &dir,
        &[Entry {
            source: &a,
            bytes: None,
        }],
    );
    rewrite(&path, |lines| lines.insert(1, "not json".into()));
    let reason = expect_check_error(&path, &["a"]);
    assert!(reason.contains("line 2 is not a record"), "{reason}");
}

#[test]
fn a_backup_is_never_overwritten() {
    let dir = folder("no-overwrite");
    let a = task("a");
    let entries = [Entry {
        source: &a,
        bytes: None,
    }];
    let path = written(&dir, &entries);
    let again = write_entries(&path, 42, &space("src"), Some(&space("dst")), &entries);
    assert!(matches!(again, Err(BackupError::Io(_))));
}

#[test]
fn the_bin_backup_is_in_the_backups_folder_named_for_its_space() {
    let path = bin_backup_path(Path::new("/data"), 42, &space("src"));
    assert_eq!(
        path,
        backup_dir(Path::new("/data")).join("42-src-bin-delete.jsonl")
    );
}

#[test]
fn the_path_is_in_the_backups_folder_with_the_move_log_name() {
    let path = backup_path(Path::new("/data"), 42, &space("src"), &space("dst"));
    assert_eq!(
        path,
        backup_dir(Path::new("/data")).join("42-src-to-dst.jsonl")
    );
    assert!(
        path.ends_with("anyterm/backups/42-src-to-dst.jsonl")
            || path.ends_with("anyterm\\backups\\42-src-to-dst.jsonl")
    );
}
