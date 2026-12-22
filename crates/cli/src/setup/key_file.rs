use super::*;

use std::fs::{self, OpenOptions};

use std::io::{self, IsTerminal, Write};

use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};

use anyherd_backend::ApiKey;

use crate::config::{self, Selected};

/// Returns the key to use for `selected`. Order: `ANYHERD_API_KEY` (default profile
/// only), the profile's key file, then first-run pairing when stdin is a terminal.
/// Without a terminal, pairing cannot prompt, so the function fails and says what to do.
pub async fn load_key(selected: &Selected) -> Result<ApiKey> {
    if let Some(key) = load_saved_key(selected)? {
        return Ok(key);
    }
    if !io::stdin().is_terminal() {
        bail!(
            "no API key found for profile {}. Run `{}` in a terminal to pair with Anytype, \
             or set {} (default profile only)",
            selected.name,
            auth_command(selected),
            config::ENV_API_KEY
        );
    }
    eprintln!(
        "No saved API key found for profile {}. Starting first-time pairing.",
        selected.name
    );
    pair_and_save(selected).await
}

/// The key from `ANYHERD_API_KEY` or the profile's key file, without pairing.
/// `Ok(None)` when neither has one. Only the default profile reads the variable.
pub fn load_saved_key(selected: &Selected) -> Result<Option<ApiKey>> {
    if selected.is_default {
        if let Some(key) = config::env_key(std::env::var(config::ENV_API_KEY).ok()) {
            return Ok(Some(ApiKey::new(key)?));
        }
    }
    read_key_file(&key_path(selected)?)
}

/// The command that pairs `selected`, as a hint for the user. The default profile
/// needs no `--profile`.
pub(super) fn auth_command(selected: &Selected) -> String {
    if selected.is_default && selected.name == config::DEFAULT_PROFILE {
        "anyherd auth".to_owned()
    } else {
        format!("anyherd --profile {} auth", selected.name)
    }
}

/// Where the profile's key file is, whether or not it exists.
pub fn key_path(selected: &Selected) -> Result<PathBuf> {
    let home = home_dir();
    match &selected.backend.key_file {
        Some(path) => Ok(config::expand_home(path, home.as_deref())),
        None => {
            let xdg = std::env::var("XDG_CONFIG_HOME").ok();
            config::default_key_path(&selected.name, xdg.as_deref(), home.as_deref())
                .context("cannot find a home directory for the default key file")
        }
    }
}

pub(super) fn home_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf())
}

/// `Ok(None)` when the file is missing or blank, so the caller can start pairing.
pub(super) fn read_key_file(path: &Path) -> Result<Option<ApiKey>> {
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path)
        .with_context(|| format!("cannot read API key file {}", path.display()))?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    // The error from ApiKey::new never contains the key text.
    Ok(Some(ApiKey::new(text)?))
}

/// Writes the key with owner-only permissions on Unix. On Windows the file
/// inherits the profile's ACL, which already limits it to the user.
pub fn save_key(path: &Path, key: &ApiKey) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options
        .open(path)
        .with_context(|| format!("cannot write {}", path.display()))?;
    file.write_all(key.expose_secret().as_bytes())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // `mode` only applies when the file is created; tighten an existing one too.
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// Name shown in the desktop app's approval prompt. It identifies the client, not the user.
pub(super) const APP_NAME: &str = "anyherd";
