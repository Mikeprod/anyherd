//! The profiles the TUI can switch between. The active profile pairs on first use, as
//! before. The others only load a key that is already saved, so starting the TUI
//! never asks for a second pairing. A profile without a key is listed but cannot be
//! switched to. `profile list` shows the same profiles from the files alone.

use std::path::{Path, PathBuf};

use anyherd_backend::HttpBackend;
use anyherd_core::access::Permission;
use anyhow::{bail, Context, Result};

use crate::config::{self, Config, Selected};
use crate::profile_edit;
use crate::setup;

/// One opened profile. The binary turns it into the TUI's own type, so the command
/// line does not depend on the TUI (ADR-0035).
pub struct OpenedProfile<B> {
    pub name: String,
    pub prod: bool,
    /// `None` when no key is saved for the profile yet, so it is listed but cannot be used.
    pub backend: Option<B>,
    /// The permission saved at pairing.
    pub permission: Permission,
}

/// One entry per profile, in `config::profile_names` order. `active` is the profile
/// the TUI starts on.
pub async fn open_all(
    config: &Config,
    active: &Selected,
) -> Result<Vec<OpenedProfile<HttpBackend>>> {
    let mut profiles = Vec::new();
    for name in config::profile_names(config) {
        let selected = config::select(config, Some(&name))?;
        let backend = if name == active.name {
            Some(open(&selected, &setup::load_key(&selected).await?)?)
        } else {
            match setup::load_saved_key(&selected)? {
                Some(key) => Some(open(&selected, &key)?),
                None => None,
            }
        };
        profiles.push(OpenedProfile {
            name,
            prod: selected.backend.prod,
            permission: permission_of(&selected)?,
            backend,
        });
    }
    Ok(profiles)
}

/// The permission saved when `selected` was paired. A key from `ANYHERD_API_KEY` is not
/// the one that was paired, so its permission is unknown.
fn permission_of(selected: &Selected) -> Result<Permission> {
    if selected.is_default && config::env_key(std::env::var(config::ENV_API_KEY).ok()).is_some() {
        return Ok(Permission::Unknown);
    }
    Ok(setup::saved_permission(&setup::key_path(selected)?))
}

/// The HTTP backend of `selected`, with `key`.
pub fn open(selected: &Selected, key: &anyherd_backend::ApiKey) -> Result<HttpBackend> {
    Ok(HttpBackend::new(
        &selected.backend.url,
        &selected.backend.api_version,
        key,
    )?)
}

/// What `profile list` knows about one profile. It never holds the key itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub url: String,
    pub prod: bool,
    /// True for the profile used without `--profile`.
    pub is_default: bool,
    pub key: KeyState,
    /// The permission saved at pairing.
    pub permission: Permission,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyState {
    Saved,
    Missing,
    /// The key file could not be read. The text says why, and never holds the key.
    Unreadable(String),
}

/// One row per profile, read from the config and the key files. No request is made
/// to Anytype.
pub fn rows(config: &Config) -> Result<Vec<Row>> {
    let default = config::select(config, None)?.name;
    config::profile_names(config)
        .into_iter()
        .map(|name| {
            let selected = config::select(config, Some(&name))?;
            let key = match setup::load_saved_key(&selected) {
                Ok(Some(_)) => KeyState::Saved,
                Ok(None) => KeyState::Missing,
                Err(error) => KeyState::Unreadable(format!("{error:#}")),
            };
            Ok(Row {
                is_default: name == default,
                url: selected.backend.url.clone(),
                prod: selected.backend.prod,
                permission: permission_of(&selected)?,
                name,
                key,
            })
        })
        .collect()
}

/// The table `profile list` prints. The default profile has `*`.
pub fn format_list(rows: &[Row]) -> String {
    let name_width = column_width(rows.iter().map(|row| row.name.as_str()), "NAME");
    let url_width = column_width(rows.iter().map(|row| row.url.as_str()), "URL");
    let mut lines = vec![format!(
        "  {:<name_width$}  {:<url_width$}  {:<4}  {:<14}  KEY",
        "NAME", "URL", "PROD", "ACCESS"
    )];
    for row in rows {
        let mark = if row.is_default { "*" } else { " " };
        let prod = if row.prod { "yes" } else { "no" };
        lines.push(format!(
            "{mark} {:<name_width$}  {:<url_width$}  {:<4}  {:<14}  {}",
            row.name,
            row.url,
            prod,
            access_text(row),
            key_text(&row.key, &row.name)
        ));
    }
    lines.push(String::new());
    lines.push("* the profile used without --profile".to_owned());
    lines.join("\n")
}

/// The text of the config file. A missing file has no profiles, so it reads as empty.
fn read_text(path: &Path) -> Result<String> {
    if !path.exists() {
        return Ok(String::new());
    }
    std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))
}

fn write_text(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("cannot create {}", parent.display()))?;
    }
    std::fs::write(path, text).with_context(|| format!("cannot write {}", path.display()))
}

/// `anyherd profile add`: writes the new table, then pairs it unless `pair` is false.
/// The table is kept even if pairing fails, and the message says how to pair again.
pub async fn add(path: &Path, new: &profile_edit::NewProfile, pair: bool) -> Result<()> {
    let updated = profile_edit::add(&read_text(path)?, new)?;
    write_text(path, &updated)?;
    println!("Added profile {} to {}.", new.name, path.display());
    if !pair {
        println!("Pair it with: anyherd --profile {} auth", new.name);
        return Ok(());
    }
    let config = config::parse(&updated)?;
    let selected = config::select(&config, Some(&new.name))?;
    if let Err(error) = setup::pair_and_save(&selected).await {
        println!("Pairing did not finish: {error:#}");
        println!(
            "The profile is kept. Pair it with: anyherd --profile {} auth",
            new.name
        );
    }
    Ok(())
}

pub fn set_default(path: &Path, name: &str) -> Result<()> {
    let updated = profile_edit::set_default(&read_text(path)?, name)?;
    write_text(path, &updated)?;
    println!("The default profile is now {name}. It is used without --profile.");
    Ok(())
}

/// `anyherd profile prod`: sets or clears the `prod` flag of an existing profile.
pub fn set_prod(path: &Path, name: &str, prod: bool) -> Result<()> {
    let updated = profile_edit::set_prod(&read_text(path)?, name, prod)?;
    write_text(path, &updated)?;
    if prod {
        println!("Profile {name} is now prod. Switching to it in the app asks for its name.");
    } else {
        println!("Profile {name} is no longer prod.");
    }
    Ok(())
}

/// `anyherd profile remove`. The key file stays unless `delete_key` is set, and is
/// named in the message either way.
pub fn remove(path: &Path, name: &str, delete_key: bool) -> Result<()> {
    let old = read_text(path)?;
    let config = config::parse(&old)?;
    if name != config::DEFAULT_PROFILE && !config.profiles.contains_key(name) {
        return remove_orphan_key(path, name, delete_key);
    }
    let key_path = setup::key_path(&config::select(&config, Some(name))?)?;
    let removed = profile_edit::remove(&old, name)?;
    write_text(path, &removed.text)?;
    println!("Removed profile {name} from {}.", path.display());
    if removed.was_default {
        println!("It was the default profile. Now [backend] is used without --profile.");
    }
    if !key_path.exists() {
        return Ok(());
    }
    if delete_key {
        std::fs::remove_file(&key_path)
            .with_context(|| format!("cannot delete {}", key_path.display()))?;
        remove_permission(&key_path)?;
        println!("Deleted its key file {}.", key_path.display());
    } else {
        println!(
            "Kept its key file {}. Use --delete-key to delete it.",
            key_path.display()
        );
    }
    Ok(())
}

/// A profile that is no longer in config.toml. Its table is gone, so only its default
/// key file can be found: `key_<name>` next to the config. A key file that was set with
/// `key_file` cannot be found this way and must be deleted by hand.
fn remove_orphan_key(path: &Path, name: &str, delete_key: bool) -> Result<()> {
    let home = directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf());
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    let key_path = orphan_key_path(name, xdg.as_deref(), home.as_deref())?;
    if !key_path.exists() {
        bail!(
            "no profile named {name} in {}, and no key file at {}",
            path.display(),
            key_path.display()
        );
    }
    if !delete_key {
        bail!(
            "no profile named {name} in {}. Its key file is {}. Add --delete-key to delete it",
            path.display(),
            key_path.display()
        );
    }
    std::fs::remove_file(&key_path)
        .with_context(|| format!("cannot delete {}", key_path.display()))?;
    remove_permission(&key_path)?;
    println!(
        "Deleted the key file {} of profile {name}, which is not in {}.",
        key_path.display(),
        path.display()
    );
    Ok(())
}

/// Deletes the permission saved with a key file that was deleted, if there is one.
fn remove_permission(key_path: &Path) -> Result<()> {
    let path = setup::permission_path(key_path);
    if !path.exists() {
        return Ok(());
    }
    std::fs::remove_file(&path).with_context(|| format!("cannot delete {}", path.display()))
}

/// The default key file of a profile name that is not in the config. The name is checked
/// first, so `default` (the `[backend]` key) and names that are not profiles are refused.
fn orphan_key_path(name: &str, xdg: Option<&str>, home: Option<&Path>) -> Result<PathBuf> {
    config::validate_name(name)?;
    config::default_key_path(name, xdg, home)
        .context("cannot find a home directory for the default key file")
}

#[cfg(test)]
mod orphan_tests {
    use super::*;

    #[test]
    fn an_orphan_key_is_looked_up_as_the_default_key_file() {
        let path = orphan_key_path("old", Some("/xdg"), None).unwrap();
        assert_eq!(path, PathBuf::from("/xdg/anyherd/key_old"));
    }

    #[test]
    fn the_backend_key_and_bad_names_are_never_orphan_keys() {
        assert!(orphan_key_path("default", Some("/xdg"), None).is_err());
        assert!(orphan_key_path("a b", Some("/xdg"), None).is_err());
        assert!(orphan_key_path("../x", Some("/xdg"), None).is_err());
    }
}

fn column_width<'a>(values: impl Iterator<Item = &'a str>, heading: &str) -> usize {
    values
        .map(|value| value.chars().count())
        .chain(std::iter::once(heading.len()))
        .max()
        .unwrap_or(heading.len())
}

/// `-` for a profile without a key: there is nothing to have access with.
fn access_text(row: &Row) -> &'static str {
    match row.key {
        KeyState::Missing => "-",
        _ => row.permission.label(),
    }
}

fn key_text(key: &KeyState, name: &str) -> String {
    match key {
        KeyState::Saved => "saved".to_owned(),
        KeyState::Missing => format!("missing (run anyherd --profile {name} auth)"),
        KeyState::Unreadable(reason) => format!("unreadable: {reason}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, url: &str, prod: bool, is_default: bool, key: KeyState) -> Row {
        Row {
            name: name.to_owned(),
            url: url.to_owned(),
            prod,
            is_default,
            key,
            permission: Permission::Read,
        }
    }

    #[test]
    fn the_table_marks_the_default_and_shows_each_column() {
        let text = format_list(&[
            row(
                "default",
                "http://127.0.0.1:31009",
                true,
                true,
                KeyState::Saved,
            ),
            row(
                "test",
                "http://127.0.0.1:31012",
                false,
                false,
                KeyState::Missing,
            ),
        ]);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[0].trim_end(),
            "  NAME     URL                     PROD  ACCESS          KEY"
        );
        assert!(lines[1].starts_with("* default"), "{text}");
        assert!(lines[1].contains("yes"), "{text}");
        assert!(lines[1].ends_with("saved"), "{text}");
        assert!(lines[1].contains("yes   read  "), "{text}");
        assert!(lines[2].starts_with("  test"), "{text}");
        assert!(lines[2].contains("no    -  "), "{text}");
        assert!(
            lines[2].contains("missing (run anyherd --profile test auth)"),
            "{text}"
        );
        assert!(
            text.ends_with("* the profile used without --profile"),
            "{text}"
        );
    }

    #[test]
    fn an_unreadable_key_is_reported_with_its_reason() {
        let text = format_list(&[row(
            "prod",
            "http://x",
            false,
            false,
            KeyState::Unreadable("cannot read API key file".to_owned()),
        )]);
        assert!(
            text.contains("unreadable: cannot read API key file"),
            "{text}"
        );
    }
}
