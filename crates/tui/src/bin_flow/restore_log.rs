//! The restore log: one file per restore from the Bin, in the moves folder, so the
//! log screen (`L`) lists it. It is written before the first restore call, and
//! each object is logged as it is restored. A restore whose log cannot be written
//! does not run.

use std::path::{Path, PathBuf};

use anyherd_core::SpaceId;
use anyherd_move::{log_dir, restore_log_file_name, FileLog, LogError, Record};

use super::Targets;

pub struct RestoreLog {
    file: FileLog,
    path: PathBuf,
}

impl RestoreLog {
    /// Creates the log in `<data>/anyherd/moves` and writes its start record, listing
    /// every object of the restore. An error says why nothing was restored.
    pub fn open(
        data: &Path,
        started: u64,
        space: &SpaceId,
        targets: &Targets,
    ) -> Result<Self, String> {
        let path = log_dir(data).join(restore_log_file_name(started, space.as_str()));
        let mut file = FileLog::create(&path).map_err(|error| refused(&path, &error))?;
        let start = Record::RestoreStart {
            started,
            space: space.as_str().to_owned(),
            ids: targets.iter().map(|(id, _)| id.to_string()).collect(),
        };
        file.append(&start)
            .map_err(|error| refused(&path, &error))?;
        Ok(Self { file, path })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn restored(&mut self, id: &impl ToString, name: &str) -> Result<(), LogError> {
        self.file.append(&Record::Restored {
            id: id.to_string(),
            name: name.to_owned(),
        })
    }

    pub fn stopped(
        &mut self,
        id: &impl ToString,
        name: &str,
        detail: &str,
    ) -> Result<(), LogError> {
        self.file.append(&Record::RestoreStopped {
            id: id.to_string(),
            name: name.to_owned(),
            detail: detail.to_owned(),
        })
    }
}

fn refused(path: &Path, error: &LogError) -> String {
    format!(
        "the restore log could not be written at {}, so nothing was restored: {error}",
        path.display()
    )
}
