//! Records, file names and readers for the move log.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// One action of a move. The `kind` field names it in the file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Record {
    /// The move as planned, before any write.
    Plan {
        started: u64,
        source: String,
        target: String,
        roots: Vec<String>,
        to_move: Vec<String>,
    },
    /// Written before a copy is created, so a crash during the create is visible.
    /// `at` is when the create started, in seconds since 1970 (UTC). Zero means the
    /// record was written before `at` existed, so recovery has no time to match.
    CopyIntent {
        old: String,
        type_key: String,
        #[serde(default)]
        at: u64,
    },
    /// The copy exists. `new` is the id the API returned.
    Copy { old: String, new: String },
    /// A copy a crashed run made and did not log. The next run adopts the one
    /// object in the target that matches it (DESIGN.md section 7, "Move log").
    Adopted { old: String, new: String },
    /// An object already in the target equals the copy, so none was created. `new`
    /// is that object's id. Nothing may delete it: it was not created here.
    Reuse { old: String, new: String },
    /// A moved object still links to an object that stays in the source space.
    KeptLink { object: String, target_old: String },
    /// A link from a copy to another moved object, rewritten to that object's copy.
    LinkRewrite {
        object_old: String,
        object_new: String,
        target_old: String,
        target_new: String,
    },
    /// A link from a copy to an object that is not moved, removed from the copy.
    Drop {
        object_old: String,
        object_new: String,
        target_old: String,
    },
    /// The result of re-reading the target before any source delete.
    Verify { passed: bool, detail: String },
    /// A source object was deleted after verify passed. `permanent` is false when
    /// it went to the source Bin, true when it was deleted for good.
    Delete {
        id: String,
        #[serde(default)]
        permanent: bool,
    },
    /// The start of a restore from the Bin, written before the first restore call.
    /// `space` is the space the objects are restored in; `ids` are them all.
    RestoreStart {
        started: u64,
        space: String,
        ids: Vec<String>,
    },
    /// An object restored from the Bin.
    Restored { id: String, name: String },
    /// The restore stopped at this object, which was not restored. `detail` says why.
    RestoreStopped {
        id: String,
        name: String,
        detail: String,
    },
}

#[derive(Debug, Error)]
pub enum LogError {
    #[error("move log i/o failed: {0}")]
    Io(#[from] io::Error),

    #[error("move log line {line} is not a record: {source}")]
    Parse {
        line: usize,
        #[source]
        source: serde_json::Error,
    },
}

/// `$data/anyherd/moves`, where the logs live. `data` is the user's data directory.
#[must_use]
pub fn log_dir(data: &Path) -> PathBuf {
    data.join("anyherd").join("moves")
}

/// `<started>-<source>-to-<target>.jsonl`, as DESIGN.md section 7 names it.
#[must_use]
pub fn log_file_name(started: u64, source: &str, target: &str) -> String {
    format!("{started}-{source}-to-{target}.jsonl")
}

/// `<started>-<space>-restore.jsonl`: the log of a restore from the Bin, in the same folder.
#[must_use]
pub fn restore_log_file_name(started: u64, space: &str) -> String {
    format!("{started}-{space}-restore.jsonl")
}

/// An open log file. Every append is synced before it returns.
pub struct FileLog {
    file: File,
}

impl FileLog {
    /// Creates a new log file. Fails if the file already exists, so two moves
    /// never share a log.
    pub fn create(path: &Path) -> Result<Self, LogError> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let file = OpenOptions::new().write(true).create_new(true).open(path)?;
        Ok(Self { file })
    }

    /// Appends one record and syncs it to disk. Call before the side effect.
    pub fn append(&mut self, record: &Record) -> Result<(), LogError> {
        write_record(&mut self.file, record)?;
        self.file.sync_data()?;
        Ok(())
    }
}

/// Writes one record as one JSON line, without syncing. The sink decides durability.
pub fn write_record(out: &mut impl Write, record: &Record) -> Result<(), LogError> {
    let line =
        serde_json::to_string(record).map_err(|source| LogError::Parse { line: 0, source })?;
    out.write_all(line.as_bytes())?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

/// Reads a whole log. Blank lines are skipped. A bad line is an error, because
/// recovery must not act on a log it cannot read in full.
pub fn parse(text: &str) -> Result<Vec<Record>, LogError> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str(line).map_err(|source| LogError::Parse {
                line: index + 1,
                source,
            })
        })
        .collect()
}

/// `old -> new` for every copy the log records. Later records for the same old id win.
#[must_use]
pub fn id_map(records: &[Record]) -> BTreeMap<String, String> {
    records
        .iter()
        .filter_map(|record| match record {
            Record::Copy { old, new }
            | Record::Reuse { old, new }
            | Record::Adopted { old, new } => Some((old.clone(), new.clone())),
            _ => None,
        })
        .collect()
}

/// A copy that was started and has no record of its id. It may exist in the target
/// without the log naming it. `at` is the start time of its intent, or 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnfinishedCopy {
    pub old: String,
    pub type_key: String,
    pub at: u64,
}

/// The copies started and not recorded, in old-id order. An id that was started
/// more than once takes its last intent, since an earlier attempt may have crashed.
#[must_use]
pub fn unfinished_copies(records: &[Record]) -> Vec<UnfinishedCopy> {
    let done = id_map(records);
    records
        .iter()
        .filter_map(|record| match record {
            Record::CopyIntent { old, type_key, at } if !done.contains_key(old) => Some((
                old.clone(),
                UnfinishedCopy {
                    old: old.clone(),
                    type_key: type_key.clone(),
                    at: *at,
                },
            )),
            _ => None,
        })
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}

/// The new ids of every copy the log holds, adopted ones included. No caller reads
/// them yet: a rollback, which is not built (ADR-0019), would delete these in the
/// target. A reused object is not among them.
#[must_use]
pub fn created_copies(records: &[Record]) -> Vec<String> {
    records
        .iter()
        .filter_map(|record| match record {
            Record::Copy { new, .. } | Record::Adopted { new, .. } => Some(new.clone()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(old: &str, new: &str) -> Record {
        Record::Copy {
            old: old.into(),
            new: new.into(),
        }
    }

    fn intent(old: &str) -> Record {
        Record::CopyIntent {
            old: old.into(),
            type_key: "task".into(),
            at: 0,
        }
    }

    #[test]
    fn every_kind_round_trips_as_one_json_line() {
        let records = vec![
            Record::Plan {
                started: 1,
                source: "s".into(),
                target: "t".into(),
                roots: vec!["a".into()],
                to_move: vec!["a".into(), "b".into()],
            },
            intent("a"),
            copy("a", "a2"),
            Record::Adopted {
                old: "b".into(),
                new: "b2".into(),
            },
            Record::KeptLink {
                object: "k".into(),
                target_old: "a".into(),
            },
            Record::LinkRewrite {
                object_old: "a".into(),
                object_new: "a2".into(),
                target_old: "b".into(),
                target_new: "b2".into(),
            },
            Record::Drop {
                object_old: "a".into(),
                object_new: "a2".into(),
                target_old: "x".into(),
            },
            Record::Verify {
                passed: true,
                detail: "2 copies".into(),
            },
            Record::Delete {
                id: "a".into(),
                permanent: false,
            },
        ];
        let mut buffer = Vec::new();
        for record in &records {
            write_record(&mut buffer, record).unwrap();
        }
        let text = String::from_utf8(buffer).unwrap();
        assert_eq!(text.lines().count(), records.len());
        assert!(text.lines().next().unwrap().contains("\"kind\":\"plan\""));
        assert_eq!(parse(&text).unwrap(), records);
    }

    #[test]
    fn the_id_map_gives_old_to_new_for_each_copy() {
        let records = vec![intent("a"), copy("a", "a2"), intent("b"), copy("b", "b2")];
        let map = id_map(&records);
        assert_eq!(map.get("a").map(String::as_str), Some("a2"));
        assert_eq!(map.get("b").map(String::as_str), Some("b2"));
        assert_eq!(created_copies(&records), ["a2", "b2"]);
    }

    #[test]
    fn a_copy_started_but_not_recorded_is_reported() {
        let records = vec![intent("a"), copy("a", "a2"), intent("b")];
        let pending = unfinished_copies(&records);
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].old, "b");
        assert_eq!(created_copies(&records), ["a2"]);
    }

    #[test]
    fn a_bad_line_stops_the_read_with_its_line_number() {
        let text = "{\"kind\":\"delete\",\"id\":\"a\"}\nnot json\n";
        match parse(text) {
            Err(LogError::Parse { line, .. }) => assert_eq!(line, 2),
            other => panic!("expected a parse error, got {other:?}"),
        }
    }

    #[test]
    fn blank_lines_are_skipped() {
        let text = "\n{\"kind\":\"delete\",\"id\":\"a\"}\n\n";
        assert_eq!(
            parse(text).unwrap(),
            vec![Record::Delete {
                id: "a".into(),
                permanent: false
            }]
        );
    }

    #[test]
    fn the_file_name_follows_the_design() {
        let dir = log_dir(Path::new("/data"));
        assert!(dir.ends_with("anyherd/moves") || dir.ends_with("anyherd\\moves"));
        assert_eq!(log_file_name(42, "src", "dst"), "42-src-to-dst.jsonl");
        assert_eq!(restore_log_file_name(42, "src"), "42-src-restore.jsonl");
    }

    #[test]
    fn a_file_log_appends_and_refuses_to_overwrite() {
        let dir = std::env::temp_dir().join(format!("anyherd-move-test-{}", std::process::id()));
        let path = dir.join("one.jsonl");
        let _ = fs::remove_dir_all(&dir);

        let mut log = FileLog::create(&path).unwrap();
        log.append(&intent("a")).unwrap();
        log.append(&copy("a", "a2")).unwrap();
        drop(log);

        let records = parse(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(created_copies(&records), ["a2"]);
        assert!(
            FileLog::create(&path).is_err(),
            "an existing log is not reused"
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
