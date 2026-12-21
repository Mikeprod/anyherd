//! The copy run of a move (DESIGN.md sections 7 and 8): reads the sources, takes the
//! backup, writes the move log and copies the objects. The TUI and `anyterm move` both
//! run it, so both take the same path (ADR-0006, ADR-0035).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::Backend;
use anyterm_core::plan::Plan;
use anyterm_core::{ObjectId, SpaceId};

use crate::backup::{self, BackupError};
use crate::log::{log_dir, log_file_name, FileLog};
use crate::{input, run_and_delete_decided, DefaultDecision, ExecError, Report, SourceAction};

/// The name of each object a copy run may mention, by id. An empty name means the object
/// has none. Built from the review when the copy screen opens (ADR-0024).
pub type ObjectNames = BTreeMap<ObjectId, String>;

/// Copies the planned objects and writes the move log. Returns the log's path,
/// or why there is none, with the report or the failure. `progress` is called
/// after each object is written. `action` says what happens to the originals once
/// their copies verify (DESIGN.md section 7, step 9). The backup is always taken
/// before the first write, whatever the action. The command line runs the same
/// path (`anyterm move`).
/// `copy_objects_decided` with no answers to the default templates: a move that
/// would replace the target's default is refused. The command line uses this.
#[allow(clippy::too_many_arguments)]
pub async fn copy_objects<B: Backend, P: FnMut(usize, usize)>(
    backend: &B,
    source: &SpaceId,
    plan: &Plan,
    roots: &[ObjectId],
    confirmed: &[ObjectId],
    names: &ObjectNames,
    started: u64,
    action: SourceAction,
    progress: &mut P,
) -> (String, Result<Report, String>) {
    copy_objects_decided(
        backend,
        source,
        plan,
        roots,
        confirmed,
        &[],
        names,
        started,
        action,
        progress,
    )
    .await
}

/// Copies the planned objects and writes the move log, as `copy_objects`, with the
/// user's answers to the default templates (`defaults`).
#[allow(clippy::too_many_arguments)]
pub async fn copy_objects_decided<B: Backend, P: FnMut(usize, usize)>(
    backend: &B,
    source: &SpaceId,
    plan: &Plan,
    roots: &[ObjectId],
    confirmed: &[ObjectId],
    defaults: &[DefaultDecision],
    names: &ObjectNames,
    started: u64,
    action: SourceAction,
    progress: &mut P,
) -> (String, Result<Report, String>) {
    let path = match move_log_path(started, source, &plan.target) {
        Ok(path) => path,
        Err(error) => return (String::new(), Err(error)),
    };
    let backup_path = match backup_path_for(started, source, &plan.target) {
        Ok(path) => path,
        Err(error) => return (String::new(), Err(error)),
    };
    let result = execute_copy(
        backend,
        source,
        plan,
        roots,
        confirmed,
        defaults,
        names,
        &path,
        &backup_path,
        started,
        action,
        progress,
    )
    .await;
    // An empty string means there is no log: a refused run removes its own.
    let log = if path.exists() {
        path.display().to_string()
    } else {
        String::new()
    };
    (log, result)
}

/// Reads the sources, backs them up, then copies. The backup is written and read
/// back before the log is created, so a failed backup writes nothing
/// (DESIGN.md section 8).
#[allow(clippy::too_many_arguments)]
pub(super) async fn execute_copy<B: Backend, P: FnMut(usize, usize)>(
    backend: &B,
    source: &SpaceId,
    plan: &Plan,
    roots: &[ObjectId],
    confirmed: &[ObjectId],
    defaults: &[DefaultDecision],
    names: &ObjectNames,
    path: &Path,
    backup_path: &Path,
    started: u64,
    action: SourceAction,
    progress: &mut P,
) -> Result<Report, String> {
    let sources = input::read_sources(backend, source, plan)
        .await
        .map_err(|error| read_failure_text(&error, names))?;
    backup::write(backend, plan, &sources, backup_path, started)
        .await
        .map_err(|error| backup_text(&error, backup_path, names))?;
    let mut log = FileLog::create(path).map_err(|error| error.to_string())?;
    let outcome = run_and_delete_decided(
        backend,
        &mut log,
        plan,
        roots,
        &sources,
        &[],
        confirmed,
        defaults,
        started,
        action,
        progress,
    )
    .await;
    let mut report = match outcome {
        Ok(report) => report,
        Err(error) => {
            let message = run_failure_text(&error, names);
            return Err(match discard_refused_run(path, backup_path) {
                Ok(()) => message,
                Err(io) => format!("{message} The empty move log could not be removed: {io}"),
            });
        }
    };
    report.backup = Some(backup_path.to_path_buf());
    Ok(report)
}

/// The text the copy screen shows for a run that failed. The screen shows no ids
/// (ADR-0024): every object is named from `names`, and the move log keeps the ids.
fn run_failure_text(error: &ExecError, names: &ObjectNames) -> String {
    exec_text(error, names)
}

/// The text for a read before any write. The object is named when the error says which
/// one it is for. Nothing has been written.
fn read_failure_text(error: &ExecError, names: &ObjectNames) -> String {
    match error {
        ExecError::OnObject { object, error } => format!(
            "{} could not be read, so nothing was written: {}",
            object_label(object, names),
            exec_text(error, names)
        ),
        other => exec_text(other, names),
    }
}

/// The text for a backup that failed before any write. The path is kept, since the user
/// may need to find the file.
fn backup_text(error: &BackupError, backup_path: &Path, names: &ObjectNames) -> String {
    let detail = match error {
        BackupError::MissingSource(id) => format!("{} has no source data", object_label(id, names)),
        BackupError::Read(error) => exec_text(error, names),
        other => other.to_string(),
    };
    format!(
        "backup failed; nothing was copied or deleted. The backup is at {}: {detail}",
        backup_path.display()
    )
}

const VERIFY_TEXT: &str = "verify failed: the copies do not match their sources. The originals were not deleted. The move log has the details.";

/// The text for any copy error, with each object named from `names` and no id in it.
/// Every variant is listed, so a new one has to say how it is shown.
pub fn exec_text(error: &ExecError, names: &ObjectNames) -> String {
    match error {
        ExecError::NeedsFetch(ids) => needs_fetch_text(ids.len()),
        ExecError::Unfinished(ids) => unfinished_text(ids, names),
        ExecError::AmbiguousRecovery { old, candidates } => {
            ambiguous_text(old, candidates.len(), names)
        }
        ExecError::NoCopy(id) => format!("{} has no copy yet", object_label(id, names)),
        ExecError::MissingSource(id) => {
            format!("no source data was read for {}", object_label(id, names))
        }
        ExecError::Unbuilt { id, kind } => format!(
            "{} is a {kind} object, which this move does not copy yet",
            object_label(id, names)
        ),
        ExecError::KeptLink { copy, target } => kept_link_text(copy, target, names),
        ExecError::Unplanned { copy, target } => format!(
            "{} links to {}, which the plan does not place",
            object_label(copy, names),
            object_label(target, names)
        ),
        ExecError::MentionNotFound { object, text } => format!(
            "the mention of {text:?} in {} is not in its markdown, so it cannot be placed",
            object_label(object, names)
        ),
        ExecError::MentionCycle(id) => format!(
            "{} mentions itself or a cycle of moved objects, and a copy cannot name a copy not yet made",
            object_label(id, names)
        ),
        ExecError::OnObject { object, error } => {
            format!("{}: {}", object_label(object, names), exec_text(error, names))
        }
        ExecError::Planner(anyterm_core::plan::PlanError::UnknownRoot(id)) => {
            format!("{} is not in the graph", object_label(id, names))
        }
        ExecError::Verify(_) => VERIFY_TEXT.into(),
        // These carry no object id: their own message is already in names or counts.
        ExecError::Undecided(_)
        | ExecError::UnconfirmedDuplicates(_)
        | ExecError::NestedCollection { .. }
        | ExecError::TemplateDiffers { .. }
        | ExecError::DefaultUndecided { .. }
        | ExecError::Log(_)
        | ExecError::Backend(_)
        | ExecError::Planner(_) => error.to_string(),
    }
}

fn needs_fetch_text(count: usize) -> String {
    let noun = if count == 1 { "object" } else { "objects" };
    format!("{count} {noun} could not be read, so the move cannot run. Nothing was written.")
}

/// The name of the object with `id`. An object with no name is said so; an id that is
/// not in `names` is described as outside the move.
fn object_label(id: &ObjectId, names: &ObjectNames) -> String {
    match names.get(id) {
        Some(name) if name.is_empty() => "an object without a name".into(),
        Some(name) => name.clone(),
        None => "an object outside the move".into(),
    }
}

fn kept_link_text(copy: &ObjectId, target: &ObjectId, names: &ObjectNames) -> String {
    let target = object_label(target, names);
    format!(
        "{} links to {target}, which stays in the source through a property. A property link cannot keep a reference: choose Move or Drop for {target} in the review.",
        object_label(copy, names)
    )
}

fn unfinished_text(ids: &[String], names: &ObjectNames) -> String {
    let labels = ids
        .iter()
        .map(|old| object_label(&ObjectId::new(old.clone()), names))
        .collect::<Vec<_>>()
        .join(", ");
    let (noun, verb) = if ids.len() == 1 {
        ("copy", "was")
    } else {
        ("copies", "were")
    };
    format!(
        "the {noun} of {labels} {verb} started but not recorded, and the log has no time to match. Check the target for the copies before running the move again. The move log keeps their ids."
    )
}

fn ambiguous_text(old: &str, candidates: usize, names: &ObjectNames) -> String {
    let name = object_label(&ObjectId::new(old.to_owned()), names);
    format!(
        "the copy of {name} was started and not recorded, and {candidates} objects in the target may be it. Delete the ones that are not the copy, then run the move again. The move log keeps their ids."
    )
}

/// `$XDG_DATA_HOME/anyterm/moves/<started>-<source>-to-<target>.jsonl`, falling
/// back to `~/.local/share` (DESIGN.md section 7, move log).
/// Removes the log and the backup of a run that wrote no record, so a refused move
/// leaves no files. A log with any line is kept, since its run did something.
fn discard_refused_run(path: &Path, backup_path: &Path) -> std::io::Result<()> {
    let empty = std::fs::metadata(path).is_ok_and(|meta| meta.len() == 0);
    if !empty {
        return Ok(());
    }
    std::fs::remove_file(path)?;
    if backup_path.exists() {
        std::fs::remove_file(backup_path)?;
    }
    Ok(())
}

pub(super) fn move_log_path(
    started: u64,
    source: &SpaceId,
    target: &SpaceId,
) -> Result<PathBuf, String> {
    let data = data_home().ok_or("no data folder: set XDG_DATA_HOME or HOME")?;
    let name = log_file_name(started, source.as_str(), target.as_str());
    Ok(log_dir(&data).join(name))
}

/// `$XDG_DATA_HOME/anyterm/backups/<started>-<source>-to-<target>.jsonl`, the
/// backup taken before the move (DESIGN.md section 8).
pub(super) fn backup_path_for(
    started: u64,
    source: &SpaceId,
    target: &SpaceId,
) -> Result<PathBuf, String> {
    let data = data_home().ok_or("no data folder: set XDG_DATA_HOME or HOME")?;
    Ok(backup::backup_path(&data, started, source, target))
}

pub fn data_home() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(PathBuf::from(home).join(".local").join("share"))
}

pub fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

#[cfg(test)]
mod name_tests {
    use super::*;

    fn names(pairs: &[(&str, &str)]) -> ObjectNames {
        pairs
            .iter()
            .map(|(id, name)| (ObjectId::new(*id), (*name).to_owned()))
            .collect()
    }

    fn id(value: &str) -> ObjectId {
        ObjectId::new(value)
    }

    fn assert_no_ids(text: &str) {
        assert!(!text.contains("bafy") && !text.contains("copy-"), "{text}");
    }

    #[test]
    fn a_missing_copy_is_named_by_its_source() {
        let names = names(&[("bafy-a", "Write report")]);

        let text = run_failure_text(&ExecError::NoCopy(id("bafy-a")), &names);

        assert_eq!(text, "Write report has no copy yet");
    }

    #[test]
    fn a_link_to_an_object_outside_the_move_is_described_not_named_by_id() {
        let names = names(&[("bafy-a", "Write report")]);
        let error = ExecError::Unplanned {
            copy: id("bafy-a"),
            target: id("bafy-x"),
        };

        let text = run_failure_text(&error, &names);

        assert_eq!(
            text,
            "Write report links to an object outside the move, which the plan does not place"
        );
    }

    #[test]
    fn a_kept_link_names_the_source_and_describes_the_target() {
        let names = names(&[("bafy-a", "Write report")]);
        let error = ExecError::KeptLink {
            copy: id("bafy-a"),
            target: id("bafy-x"),
        };

        let text = run_failure_text(&error, &names);

        assert!(
            text.starts_with("Write report links to an object outside the move"),
            "{text}"
        );
        assert_no_ids(&text);
    }

    #[test]
    fn an_unbuilt_kind_is_named_by_its_source() {
        let names = names(&[("bafy-a", "Q3 board")]);
        let error = ExecError::Unbuilt {
            id: id("bafy-a"),
            kind: "collection",
        };

        let text = run_failure_text(&error, &names);

        assert_eq!(
            text,
            "Q3 board is a collection object, which this move does not copy yet"
        );
    }

    #[test]
    fn a_source_with_no_name_is_described_without_its_id() {
        let names = names(&[("bafy-a", "")]);

        let text = run_failure_text(&ExecError::MentionCycle(id("bafy-a")), &names);

        assert!(
            text.starts_with("an object without a name mentions itself"),
            "{text}"
        );
        assert_no_ids(&text);
    }

    #[test]
    fn a_verify_failure_shows_no_ids_whatever_the_detail_names() {
        let names = names(&[("bafy-a", "Write report")]);
        let error = ExecError::Verify("copy-1 does not match bafy-a".into());

        let text = run_failure_text(&error, &names);

        assert_eq!(text, VERIFY_TEXT);
    }

    #[test]
    fn an_unfinished_copy_is_named_and_points_to_the_log_for_ids() {
        let names = names(&[("bafy-a", "Write report")]);

        let text = run_failure_text(&ExecError::Unfinished(vec!["bafy-a".into()]), &names);

        assert!(
            text.starts_with("the copy of Write report was started"),
            "{text}"
        );
        assert!(text.contains("The move log keeps their ids."), "{text}");
        assert_no_ids(&text);
    }

    #[test]
    fn an_ambiguous_recovery_counts_the_candidates_and_shows_no_ids() {
        let names = names(&[("bafy-a", "Write report")]);
        let error = ExecError::AmbiguousRecovery {
            old: "bafy-a".into(),
            candidates: vec!["copy-1".into(), "copy-2".into()],
        };

        let text = run_failure_text(&error, &names);

        assert!(
            text.starts_with(
                "the copy of Write report was started and not recorded, and 2 objects"
            ),
            "{text}"
        );
        assert_no_ids(&text);
    }

    #[test]
    fn a_read_failure_before_the_copy_names_the_object() {
        let names = names(&[("bafy-a", "Write report")]);
        let error = ExecError::OnObject {
            object: id("bafy-a"),
            error: Box::new(ExecError::Undecided(1)),
        };

        let text = read_failure_text(&error, &names);

        assert_eq!(
            text,
            "Write report could not be read, so nothing was written: the plan still has 1 undecided dependencies"
        );
    }

    #[test]
    fn a_planner_error_names_its_root() {
        let names = names(&[("bafy-a", "Write report")]);
        let error = ExecError::Planner(anyterm_core::plan::PlanError::UnknownRoot(id("bafy-a")));

        let text = run_failure_text(&error, &names);

        assert_eq!(text, "Write report is not in the graph");
    }

    #[test]
    fn a_backup_failure_names_the_object_and_keeps_the_path() {
        let names = names(&[("bafy-a", "Write report")]);
        let path = Path::new("backups/one.jsonl");

        let text = backup_text(&BackupError::MissingSource(id("bafy-a")), path, &names);

        assert!(text.contains("Write report has no source data"), "{text}");
        assert!(text.contains("backups/one.jsonl"), "{text}");
        assert_no_ids(&text);
    }

    /// Every error that carries an id is shown without it, when the id has a name in
    /// the lookup. This is the check that no id reaches the screen by a path that
    /// forgot to name it.
    #[test]
    fn no_copy_error_shows_the_id_of_a_named_object() {
        let names = names(&[("bafy-a", "Write report")]);
        let errors = [
            ExecError::NoCopy(id("bafy-a")),
            ExecError::MissingSource(id("bafy-a")),
            ExecError::Unbuilt {
                id: id("bafy-a"),
                kind: "file",
            },
            ExecError::KeptLink {
                copy: id("bafy-a"),
                target: id("bafy-x"),
            },
            ExecError::Unplanned {
                copy: id("bafy-x"),
                target: id("bafy-a"),
            },
            ExecError::MentionNotFound {
                object: id("bafy-a"),
                text: "Probe".into(),
            },
            ExecError::MentionCycle(id("bafy-a")),
            ExecError::OnObject {
                object: id("bafy-a"),
                error: Box::new(ExecError::NoCopy(id("bafy-a"))),
            },
            ExecError::Unfinished(vec!["bafy-a".into()]),
            ExecError::AmbiguousRecovery {
                old: "bafy-a".into(),
                candidates: vec!["copy-1".into()],
            },
            ExecError::Planner(anyterm_core::plan::PlanError::UnknownRoot(id("bafy-a"))),
        ];
        for error in &errors {
            assert_no_ids(&run_failure_text(error, &names));
            assert_no_ids(&read_failure_text(error, &names));
        }
    }
}

#[cfg(test)]
mod discard_tests {
    use super::discard_refused_run;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "anyterm-copy-run-test-{}-{name}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
    #[test]
    fn a_refused_run_removes_its_empty_log_and_backup() {
        let dir = scratch("empty");
        let log = dir.join("log.jsonl");
        let backup = dir.join("backup.json");
        std::fs::write(&log, "").unwrap();
        std::fs::write(&backup, "{}").unwrap();

        discard_refused_run(&log, &backup).unwrap();

        assert!(!log.exists());
        assert!(!backup.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_log_with_a_record_is_kept_with_its_backup() {
        let dir = scratch("kept");
        let log = dir.join("log.jsonl");
        let backup = dir.join("backup.json");
        std::fs::write(&log, "{\"kind\":\"plan\"}\n").unwrap();
        std::fs::write(&backup, "{}").unwrap();

        discard_refused_run(&log, &backup).unwrap();

        assert!(log.exists());
        assert!(backup.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
