use std::path::Path;

use anyterm_backend::{Backend, BackendError};
use anyterm_core::SpaceId;

use super::restore_log::RestoreLog;
use super::{backup_before_delete, DeleteReport, RestoreReport, Targets};

/// Restores each object in order, stopping at the first failure. Each restore is
/// logged under `data` (see `restore_log`); when the log cannot be written, nothing
/// is restored. A restore that stops is logged with its reason.
pub async fn restore_into<B: Backend>(
    backend: &B,
    space: &SpaceId,
    targets: &Targets,
    data: &Path,
    started: u64,
) -> RestoreReport {
    let mut log = match RestoreLog::open(data, started, space, targets) {
        Ok(log) => log,
        Err(reason) => {
            return RestoreReport {
                stopped: Some(reason),
                ..RestoreReport::default()
            }
        }
    };
    let mut report = RestoreReport {
        log: Some(log.path().to_path_buf()),
        ..RestoreReport::default()
    };
    for (id, name) in targets {
        match backend.restore_object(space, id).await {
            Ok(()) => {
                report.done.push(id.clone());
                if let Err(error) = log.restored(id, name) {
                    report.stopped = Some(format!(
                        "{name} was restored, but the restore log could not record it: {error}"
                    ));
                    break;
                }
            }
            Err(error) => {
                let reason = format!("restore of {name} stopped: {error}");
                report.stopped = Some(match log.stopped(id, name, &error.to_string()) {
                    Ok(()) => reason,
                    Err(log_error) => {
                        format!("{reason}; the restore log could not record it: {log_error}")
                    }
                });
                break;
            }
        }
    }
    report
}

/// Permanently deletes the objects. The backup runs first; when it refuses, no
/// delete call is made. An object the key did not create is named and skipped;
/// any other failure stops the run.
pub async fn delete_for_good<B: Backend>(
    backend: &B,
    space: &SpaceId,
    targets: &Targets,
) -> DeleteReport {
    let ids: Vec<_> = targets.iter().map(|(id, _)| id.clone()).collect();
    match backup_before_delete(backend, space, &ids).await {
        Ok(path) => DeleteReport {
            backup: Some(path),
            ..delete_each(backend, space, targets).await
        },
        Err(reason) => DeleteReport {
            stopped: Some(reason),
            ..DeleteReport::default()
        },
    }
}

/// The delete loop. Only `delete_for_good` calls it, after a successful backup.
pub(super) async fn delete_each<B: Backend>(
    backend: &B,
    space: &SpaceId,
    targets: &Targets,
) -> DeleteReport {
    let mut report = DeleteReport::default();
    for (id, name) in targets {
        match backend.delete_object(space, id, true).await {
            Ok(()) => report.done.push(id.clone()),
            Err(BackendError::NotCreatedByKey) => report.created_in_app.push(name.clone()),
            Err(error) => {
                report.stopped = Some(format!("delete of {name} stopped: {error}"));
                break;
            }
        }
    }
    report
}
