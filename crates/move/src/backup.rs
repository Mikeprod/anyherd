//! The backup taken before a move (DESIGN.md section 8). It holds each original
//! the move will copy, and the bytes of each file, so a move can be undone by hand.
//! It is always on: there is no switch.
//!
//! Format: JSON lines at `<data>/anyterm/backups/<started>-<source>-to-<target>.jsonl`.
//! One header, one `object` record per original in plan order, then an `end`
//! record. The bytes of each file go to `<stem>.files/<index>.bin` beside it.
//!
//! `write_entries` and `check` touch only the file system, so the format and the
//! read-back check are testable without a backend. `write` downloads the file
//! bytes through `Backend`, writes, and reads the result back before it returns.

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use anyterm_backend::{Backend, BackendError};
use anyterm_core::plan::Plan;
use anyterm_core::{ObjectId, PropertyValue, SpaceId};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::exec::{Copyable, ExecError};
use crate::input;
use crate::log::log_file_name;

#[cfg(test)]
mod tests;

/// The format version written in the header.
pub const VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum BackupError {
    #[error("backup i/o failed: {0}")]
    Io(#[from] io::Error),
    #[error("backup could not be encoded: {0}")]
    Encode(#[from] serde_json::Error),
    #[error("backup could not download a file: {0}")]
    Download(#[from] BackendError),
    #[error("{0} is in the plan but no source data was read for it")]
    MissingSource(ObjectId),
    #[error("backup could not read an object: {0}")]
    Read(#[from] ExecError),
    #[error("backup {path} is not complete: {reason}")]
    Check { path: PathBuf, reason: String },
}

/// One line of the backup file. The `kind` field names it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Line {
    Header {
        version: u32,
        started: u64,
        source: String,
        /// The target of a move. `null` for a backup taken before a permanent
        /// delete, which copies nothing.
        target: Option<String>,
        objects: usize,
    },
    Object(ObjectLine),
    End {
        objects: usize,
    },
}

/// One moved original, as the executor will copy it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObjectLine {
    pub index: usize,
    pub id: String,
    pub type_key: String,
    pub name: String,
    pub markdown: String,
    pub scalars: BTreeMap<String, Scalar>,
    pub references: BTreeMap<String, Vec<String>>,
    pub body_links: Vec<String>,
    pub mentions: Vec<MentionLine>,
    pub members: Vec<String>,
    /// Set for a file object only: where its bytes are, and how many.
    pub file: Option<FileLine>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MentionLine {
    pub object: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileLine {
    /// Relative to the folder of the backup file, for example `<stem>.files/0.bin`.
    pub path: String,
    pub bytes: u64,
}

/// A scalar property value. Kept apart from `PropertyValue` so text and an
/// unwritable value stay distinct on the way back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Scalar {
    Text(String),
    Number(f64),
    Checkbox(bool),
    Other(String),
}

impl From<&PropertyValue> for Scalar {
    fn from(value: &PropertyValue) -> Self {
        match value {
            PropertyValue::Text(text) => Scalar::Text(text.clone()),
            PropertyValue::Number(number) => Scalar::Number(*number),
            PropertyValue::Checkbox(checked) => Scalar::Checkbox(*checked),
            PropertyValue::Other(text) => Scalar::Other(text.clone()),
        }
    }
}

impl From<&Scalar> for PropertyValue {
    fn from(scalar: &Scalar) -> Self {
        match scalar {
            Scalar::Text(text) => PropertyValue::Text(text.clone()),
            Scalar::Number(number) => PropertyValue::Number(*number),
            Scalar::Checkbox(checked) => PropertyValue::Checkbox(*checked),
            Scalar::Other(text) => PropertyValue::Other(text.clone()),
        }
    }
}

/// One original and, for a file object, its bytes.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry<'a> {
    pub source: &'a Copyable,
    pub bytes: Option<Vec<u8>>,
}

/// `<data>/anyterm/backups`, next to the move logs.
#[must_use]
pub fn backup_dir(data_home: &Path) -> PathBuf {
    data_home.join("anyterm").join("backups")
}

/// `<data>/anyterm/backups/<started>-<source>-to-<target>.jsonl`, the same name
/// as the move log, in the backups folder.
#[must_use]
pub fn backup_path(data_home: &Path, started: u64, source: &SpaceId, target: &SpaceId) -> PathBuf {
    backup_dir(data_home).join(log_file_name(started, source.as_str(), target.as_str()))
}

/// Takes the backup of `plan.to_move` to `path`, then reads it back and checks it.
/// Downloads each file object's bytes from the source space. Any failure is an
/// error, and the caller must not start the move.
pub async fn write<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    path: &Path,
    started: u64,
) -> Result<(), BackupError> {
    let mut entries = Vec::with_capacity(plan.to_move.len());
    for id in &plan.to_move {
        let source = sources
            .iter()
            .find(|source| &source.id == id)
            .ok_or_else(|| BackupError::MissingSource(id.clone()))?;
        let bytes = if source.type_key == "file" {
            Some(backend.download_file(&plan.source, id).await?)
        } else {
            None
        };
        entries.push(Entry { source, bytes });
    }
    write_entries(path, started, &plan.source, Some(&plan.target), &entries)?;
    let expected: Vec<ObjectId> = plan.to_move.clone();
    check(path, started, &plan.source, Some(&plan.target), &expected)
}

/// Takes the backup of archived objects before a permanent delete, to `path`, then
/// reads it back and checks it. Each object is read the way a copy reads it, and
/// each file's bytes are downloaded. Nothing is copied, so the header names no
/// target. Any failure is an error, and the caller must not start the delete.
pub async fn write_bin<B: Backend>(
    backend: &B,
    space: &SpaceId,
    ids: &[ObjectId],
    path: &Path,
    started: u64,
) -> Result<(), BackupError> {
    let keys = input::reference_keys(backend, space).await?;
    let mut sources = Vec::with_capacity(ids.len());
    for id in ids {
        sources.push(input::read_copyable(backend, space, id, &keys).await?);
    }
    let mut entries = Vec::with_capacity(sources.len());
    for source in &sources {
        let bytes = if source.type_key == "file" {
            Some(backend.download_file(space, &source.id).await?)
        } else {
            None
        };
        entries.push(Entry { source, bytes });
    }
    write_entries(path, started, space, None, &entries)?;
    check(path, started, space, None, ids)
}

/// `<data>/anyterm/backups/<started>-<space>-bin-delete.jsonl`: the backup taken
/// before a permanent delete of the space's Bin objects.
#[must_use]
pub fn bin_backup_path(data_home: &Path, started: u64, space: &SpaceId) -> PathBuf {
    backup_dir(data_home).join(format!("{started}-{space}-bin-delete.jsonl"))
}

/// Writes the backup file and its file folder, syncing each. The file is created
/// with `create_new`, so an existing backup is never overwritten. `target` is
/// `None` for a backup that copies nothing.
pub fn write_entries(
    path: &Path,
    started: u64,
    source: &SpaceId,
    target: Option<&SpaceId>,
    entries: &[Entry],
) -> Result<(), BackupError> {
    let dir = path.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("backup")
        .to_owned();
    let files_name = format!("{stem}.files");
    let lines = backup_lines(started, source, target, entries, &files_name, dir)?;
    let mut out = create_new(path)?;
    for line in &lines {
        let text = serde_json::to_string(line)?;
        out.write_all(text.as_bytes())?;
        out.write_all(b"\n")?;
    }
    out.sync_all()?;
    Ok(())
}

/// Builds the lines of the file, and writes the file bytes (synced) as it goes.
fn backup_lines(
    started: u64,
    source: &SpaceId,
    target: Option<&SpaceId>,
    entries: &[Entry],
    files_name: &str,
    dir: &Path,
) -> Result<Vec<Line>, BackupError> {
    let mut lines = vec![Line::Header {
        version: VERSION,
        started,
        source: source.to_string(),
        target: target.map(ToString::to_string),
        objects: entries.len(),
    }];
    for (index, entry) in entries.iter().enumerate() {
        let file = match &entry.bytes {
            Some(bytes) => Some(write_file_bytes(dir, files_name, index, bytes)?),
            None => None,
        };
        lines.push(Line::Object(object_line(index, entry.source, file)));
    }
    lines.push(Line::End {
        objects: entries.len(),
    });
    Ok(lines)
}

/// Writes the bytes of one file object to `<files>/<index>.bin` and syncs them.
fn write_file_bytes(
    dir: &Path,
    files_name: &str,
    index: usize,
    bytes: &[u8],
) -> Result<FileLine, BackupError> {
    let folder = dir.join(files_name);
    fs::create_dir_all(&folder)?;
    let name = format!("{index}.bin");
    let mut out = create_new(&folder.join(&name))?;
    out.write_all(bytes)?;
    out.sync_all()?;
    Ok(FileLine {
        path: format!("{files_name}/{name}"),
        bytes: bytes.len() as u64,
    })
}

fn create_new(path: &Path) -> Result<File, BackupError> {
    Ok(OpenOptions::new().write(true).create_new(true).open(path)?)
}

fn object_line(index: usize, source: &Copyable, file: Option<FileLine>) -> ObjectLine {
    ObjectLine {
        index,
        id: source.id.to_string(),
        type_key: source.type_key.clone(),
        name: source.name.clone(),
        markdown: source.markdown.clone(),
        scalars: source
            .scalars
            .iter()
            .map(|(key, value)| (key.clone(), Scalar::from(value)))
            .collect(),
        references: source
            .references
            .iter()
            .map(|(key, ids)| (key.clone(), ids.iter().map(ToString::to_string).collect()))
            .collect(),
        body_links: source.body_links.iter().map(ToString::to_string).collect(),
        mentions: source
            .mentions
            .iter()
            .map(|mention| MentionLine {
                object: mention.object.to_string(),
                text: mention.text.clone(),
            })
            .collect(),
        members: source.members.iter().map(ToString::to_string).collect(),
        file,
    }
}

/// Reads the backup back and checks it against what the move expects: the header
/// and end are present, the counts agree, each object's id is the expected one in
/// order, and each file exists with its recorded size. `started`, `source` and
/// `target` must match the header.
pub fn check(
    path: &Path,
    started: u64,
    source: &SpaceId,
    target: Option<&SpaceId>,
    expected: &[ObjectId],
) -> Result<(), BackupError> {
    let text = fs::read_to_string(path)?;
    let lines = parse_lines(path, &text)?;
    let fail = |reason: String| BackupError::Check {
        path: path.to_path_buf(),
        reason,
    };
    let (header, rest) = lines
        .split_first()
        .ok_or_else(|| fail("the file is empty".into()))?;
    check_header(header, started, source, target, expected.len()).map_err(fail)?;
    let (end, objects) = rest
        .split_last()
        .ok_or_else(|| fail("the end record is missing".into()))?;
    check_end(end, expected.len()).map_err(fail)?;
    let dir = path.parent().unwrap_or(Path::new("."));
    check_objects(dir, objects, expected).map_err(fail)
}

/// The first record: the version, the move's start, source and target, and the count.
fn check_header(
    header: &Line,
    started: u64,
    source: &SpaceId,
    target: Option<&SpaceId>,
    expected: usize,
) -> Result<(), String> {
    let Line::Header {
        version,
        started: found_started,
        source: found_source,
        target: found_target,
        objects,
    } = header
    else {
        return Err("the first record is not a header".into());
    };
    if *version != VERSION {
        return Err(format!("version {version} is not {VERSION}"));
    }
    if *found_started != started
        || found_source != source.as_str()
        || found_target.as_deref() != target.map(SpaceId::as_str)
    {
        return Err("the header names another move".into());
    }
    if *objects != expected {
        return Err(format!(
            "the header says {objects} objects, the move has {expected}"
        ));
    }
    Ok(())
}

/// The last record, which must close the file with the same count.
fn check_end(end: &Line, expected: usize) -> Result<(), String> {
    match end {
        Line::End { objects } if *objects == expected => Ok(()),
        Line::End { objects } => Err(format!(
            "the end record says {objects} objects, the move has {expected}"
        )),
        _ => Err("the end record is missing".into()),
    }
}

/// The object records between the header and the end: one per expected id, in order,
/// each with its file present.
fn check_objects(dir: &Path, objects: &[Line], expected: &[ObjectId]) -> Result<(), String> {
    if objects.len() != expected.len() {
        return Err(format!(
            "{} object records were written, the move has {}",
            objects.len(),
            expected.len()
        ));
    }
    for (position, (line, id)) in objects.iter().zip(expected).enumerate() {
        let Line::Object(object) = line else {
            return Err(format!("record {position} is not an object"));
        };
        if object.index != position || object.id != id.as_str() {
            return Err(format!(
                "object {position} is {} (index {}), the move has {}",
                object.id,
                object.index,
                id.as_str()
            ));
        }
        check_file(dir, object)?;
    }
    Ok(())
}

/// A file object has a file record, and the file exists with the recorded size.
/// Any other object has none.
fn check_file(dir: &Path, object: &ObjectLine) -> Result<(), String> {
    match (&object.file, object.type_key == "file") {
        (None, false) => Ok(()),
        (None, true) => Err(format!("file object {} has no file record", object.id)),
        (Some(_), false) => Err(format!(
            "object {} has a file record but is not a file",
            object.id
        )),
        (Some(file), true) => {
            let found = fs::metadata(dir.join(&file.path)).map_err(|error| {
                format!("file {} of {} is missing: {error}", file.path, object.id)
            })?;
            if found.len() == file.bytes {
                Ok(())
            } else {
                Err(format!(
                    "file {} of {} has {} bytes, the record says {}",
                    file.path,
                    object.id,
                    found.len(),
                    file.bytes
                ))
            }
        }
    }
}

/// Parses every non-blank line. A line that is not a record is an error.
fn parse_lines(path: &Path, text: &str) -> Result<Vec<Line>, BackupError> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str(line).map_err(|error| BackupError::Check {
                path: path.to_path_buf(),
                reason: format!("line {} is not a record: {error}", index + 1),
            })
        })
        .collect()
}
