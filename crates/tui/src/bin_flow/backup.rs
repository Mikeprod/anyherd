use anyterm_backend::Backend;
use anyterm_core::{ObjectId, SpaceId};
use anyterm_move::backup;

use crate::runtime::copy_run::{data_home, unix_seconds};

/// Backs up the objects before a permanent delete (DESIGN.md section 8). Every
/// delete goes through here first, and a delete runs only after this returns Ok.
/// The backup is written to `<data>/anyterm/backups/` and checked by reading it
/// back. Any failure, including no data folder, refuses the delete. Returns the
/// backup's path, which the screen shows after the delete.
pub async fn backup_before_delete<B: Backend>(
    backend: &B,
    space: &SpaceId,
    ids: &[ObjectId],
) -> Result<String, String> {
    let data =
        data_home().ok_or("no data folder: set XDG_DATA_HOME or HOME; nothing was deleted")?;
    let started = unix_seconds();
    let path = backup::bin_backup_path(&data, started, space);
    backup::write_bin(backend, space, ids, &path, started)
        .await
        .map_err(|error| {
            format!(
                "backup failed; nothing was deleted. The backup is at {}: {error}",
                path.display()
            )
        })?;
    Ok(path.display().to_string())
}
