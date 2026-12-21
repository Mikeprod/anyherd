//! Reads the move logs for the log screen (`L`). This is IO, so it lives in the
//! runtime; the screen gets the results as `Msg`s.

use std::cmp::Ordering;
use std::ffi::OsStr;
use std::path::Path;

use anyterm_move::log::{log_dir, parse, Record};

use crate::log_flow::{LogEntry, LogSummary};

use super::copy_run::data_home;

/// The logs in `$XDG_DATA_HOME/anyterm/moves` (or `~/.local/share`), newest first.
pub(super) fn read_move_logs() -> Result<Vec<LogEntry>, String> {
    let data = data_home().ok_or("no data folder: set XDG_DATA_HOME or HOME")?;
    list_move_logs(&log_dir(&data))
}

/// The `.jsonl` logs in `dir`, newest first. A missing folder has no logs. A log
/// that cannot be read is still listed, with its error, so the user can open it.
pub(super) fn list_move_logs(dir: &Path) -> Result<Vec<LogEntry>, String> {
    let read = match std::fs::read_dir(dir) {
        Ok(read) => read,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    let mut entries = Vec::new();
    for item in read {
        let path = item.map_err(|error| error.to_string())?.path();
        if path.extension().and_then(OsStr::to_str) != Some("jsonl") {
            continue;
        }
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let summary = summarize(&path);
        entries.push(LogEntry {
            file,
            path,
            summary,
        });
    }
    entries.sort_by(newest_first);
    Ok(entries)
}

/// Reads one log and parses it whole. A bad line is an error with its line number.
pub(super) fn read_move_log(path: &Path) -> Result<Vec<Record>, String> {
    let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    parse(&text).map_err(|error| error.to_string())
}

/// The list line of a log: its start, source and target from the plan record.
fn summarize(path: &Path) -> Result<LogSummary, String> {
    let records = read_move_log(path)?;
    records
        .iter()
        .find_map(|record| match record {
            Record::Plan {
                started,
                source,
                target,
                ..
            } => Some(LogSummary {
                started: *started,
                source: source.clone(),
                target: Some(target.clone()),
                records: records.len(),
            }),
            Record::RestoreStart { started, space, .. } => Some(LogSummary {
                started: *started,
                source: space.clone(),
                target: None,
                records: records.len(),
            }),
            _ => None,
        })
        .ok_or_else(|| "no plan record, so the log has no start time".to_owned())
}

/// Readable logs by start time, newest first. Unreadable ones come last, by file name.
fn newest_first(a: &LogEntry, b: &LogEntry) -> Ordering {
    match (&a.summary, &b.summary) {
        (Ok(x), Ok(y)) => y.started.cmp(&x.started).then_with(|| b.file.cmp(&a.file)),
        (Ok(_), Err(_)) => Ordering::Less,
        (Err(_), Ok(_)) => Ordering::Greater,
        (Err(_), Err(_)) => b.file.cmp(&a.file),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A folder under the system temp directory, unique to this test. The reader
    /// is given the folder directly, so the test never reads the user's logs.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("anyterm-logs-test-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const PLAN: &str = r#"{"kind":"plan","started":100,"source":"src","target":"dst","roots":["a"],"to_move":["a"]}"#;
    const COPY: &str = r#"{"kind":"copy","old":"a","new":"a2"}"#;

    #[test]
    fn logs_are_listed_newest_first_with_unreadable_ones_last() {
        let dir = scratch("order");
        std::fs::write(
            dir.join("100-src-to-dst.jsonl"),
            format!("{PLAN}\n{COPY}\n"),
        )
        .unwrap();
        std::fs::write(
            dir.join("200-src-to-dst.jsonl"),
            r#"{"kind":"plan","started":200,"source":"src","target":"dst","roots":[],"to_move":[]}"#,
        )
        .unwrap();
        std::fs::write(dir.join("300-broken.jsonl"), "not json\n").unwrap();
        std::fs::write(dir.join("notes.txt"), "ignored").unwrap();

        let entries = list_move_logs(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        let files: Vec<&str> = entries.iter().map(|entry| entry.file.as_str()).collect();
        assert_eq!(
            files,
            [
                "200-src-to-dst.jsonl",
                "100-src-to-dst.jsonl",
                "300-broken.jsonl"
            ]
        );
        let first = entries[1].summary.as_ref().unwrap();
        assert_eq!((first.started, first.records), (100, 2));
        assert!(entries[2].summary.as_ref().unwrap_err().contains("line 1"));
    }

    #[test]
    fn a_missing_folder_has_no_logs() {
        let dir =
            std::env::temp_dir().join(format!("anyterm-logs-test-{}-missing", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(list_move_logs(&dir), Ok(vec![]));
    }

    #[test]
    fn a_log_without_a_plan_record_is_listed_with_its_error() {
        let dir = scratch("no-plan");
        std::fs::write(dir.join("5-x.jsonl"), format!("{COPY}\n")).unwrap();
        let entries = list_move_logs(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(entries.len(), 1);
        assert!(entries[0].summary.is_err());
    }

    #[test]
    fn a_bad_line_stops_the_read_with_its_line_number() {
        let dir = scratch("bad-line");
        let path = dir.join("bad.jsonl");
        std::fs::write(&path, format!("{PLAN}\nnot json\n")).unwrap();
        let result = read_move_log(&path);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(result.unwrap_err().contains("line 2"));
    }
}
