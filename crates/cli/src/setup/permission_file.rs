//! The permission Anytype granted at pairing, kept next to the key file so that
//! `profile list` can show it without a request. It holds no secret.

use std::fs;
use std::path::{Path, PathBuf};

use anyherd_core::access::Permission;
use anyhow::{Context, Result};

/// `<key file>.permission`.
pub fn permission_path(key_path: &Path) -> PathBuf {
    let mut name = key_path.as_os_str().to_owned();
    name.push(".permission");
    PathBuf::from(name)
}

/// Saves the API's word for the permission. Call it after the key is written.
pub(super) fn save_permission(key_path: &Path, permission: &str) -> Result<()> {
    let path = permission_path(key_path);
    fs::write(&path, permission).with_context(|| format!("cannot write {}", path.display()))
}

/// Unknown when nothing was saved, or when the key file changed after it: the key was
/// then replaced by hand, and the saved permission is not about it.
pub fn saved_permission(key_path: &Path) -> Permission {
    read(key_path).unwrap_or_default()
}

fn read(key_path: &Path) -> Option<Permission> {
    let path = permission_path(key_path);
    let saved = fs::metadata(&path).ok()?.modified().ok()?;
    let key = fs::metadata(key_path).ok()?.modified().ok()?;
    if key > saved {
        return None;
    }
    Some(Permission::from_api(&fs::read_to_string(path).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    #[test]
    fn a_saved_permission_is_read_back_until_the_key_changes() {
        let dir = std::env::temp_dir().join(format!("anyherd-permission-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let key = dir.join("key");
        fs::write(&key, "k").unwrap();
        assert_eq!(saved_permission(&key), Permission::Unknown);

        save_permission(&key, "read").unwrap();
        assert_eq!(saved_permission(&key), Permission::Read);

        let later = SystemTime::now() + Duration::from_secs(60);
        let file = fs::OpenOptions::new().write(true).open(&key).unwrap();
        file.set_modified(later).unwrap();
        assert_eq!(saved_permission(&key), Permission::Unknown);
        fs::remove_dir_all(&dir).unwrap();
    }
}
