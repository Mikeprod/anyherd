//! `config.toml` loading (DESIGN.md section 9). `[backend]` is the profile named
//! `default`. `[profiles.<name>]` tables are more profiles, chosen with `--profile`
//! or switched in the TUI. Other tables are ignored so later milestones can add them.
//!
//! A profile takes `url`, `kind`, `api_version` and `prod` from `[backend]` when it does
//! not set them. Its `key_file` is never inherited. A `kind` or `api_version` that is
//! missing from `[backend]` gets a default and a warning. A missing `url` or `prod` is an
//! error that names the table and the key, because a wrong guess could reach the wrong
//! Anytype instance (ADR-0050).

pub mod migrate;
mod moves;
mod version;

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;

pub use moves::{apply_moves, Moved, MOVES};
pub use version::{check_version, config_version, CONFIG_VERSION};

/// The first config file, written on the first run. Every value is set in it, so a new
/// file loads without a warning. The key is not in it: `anyherd auth` saves it.
pub const NEW_CONFIG: &str = r#"# Anyherd configuration. Anyherd created this file on its first run.
# Every value Anyherd needs is set here. Without 'url' or 'prod', Anyherd stops with an
# error that names the missing one. Without 'kind' or 'api_version', it uses a default and
# shows a warning.
#
# The API key is not in this file. `anyherd auth` pairs with the Anytype desktop app
# and saves the key in the key file, next to this file. Until then, a command that
# needs the key asks you to pair.

[settings]
# The version of this file's format. Anyherd manages it, so do not change it.
version = 1
# The profile used without --profile. Unset: the [backend] table. `anyherd profile
# default <name>` sets it.
# default_profile = "test"

[backend]
# The only value accepted in this version.
kind = "http"
# Where the Anytype desktop app listens. Change it only if Anytype uses another address.
url = "http://127.0.0.1:31009"
# The API version anyherd asks for. Change it only if Anytype asks you to.
api_version = "2025-11-08"
# The file the API key is read from and saved to. Unset: `key`, next to this file.
# key_file = "path/to/key"
# Marks this instance as real data. In the app, switching to it asks for its name.
prod = false

# More instances: add a [profiles.<name>] table for each one. A profile takes url,
# kind, api_version and prod from [backend] unless it sets them. See
# docs/user/config.md, "Several instances: profiles".
"#;

/// Writes `NEW_CONFIG` to `path` if there is no file there yet. Returns whether it wrote
/// one. An existing file is never touched.
pub fn create_if_missing(path: &Path) -> std::io::Result<bool> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(NEW_CONFIG.as_bytes())?;
    Ok(true)
}

/// Used when `[backend]` has no `kind`. The only value anyherd accepts.
pub const DEFAULT_KIND: &str = "http";
/// Used when `[backend]` has no `api_version`: the version this release is built for.
pub const DEFAULT_API_VERSION: &str = "2025-11-08";

pub const ENV_API_KEY: &str = "ANYHERD_API_KEY";
/// The name of the `[backend]` table. It cannot be used as a `[profiles.<name>]` name.
pub const DEFAULT_PROFILE: &str = "default";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub backend: BackendConfig,
    /// The profile used when `--profile` is not given. Unset means `[backend]`.
    pub default_profile: Option<String>,
    pub profiles: BTreeMap<String, BackendConfig>,
}

/// A config that loaded, and what the user should know about how it loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loaded {
    pub config: Config,
    pub warnings: Vec<ConfigWarning>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigWarning {
    /// `table` has no `key`, so `value` was used.
    Default {
        table: String,
        key: &'static str,
        value: String,
    },
    /// A setting is still at its old name or place. `line` sets it in the new one.
    Moved {
        from: String,
        to: String,
        line: String,
    },
}

impl ConfigWarning {
    /// The warning as the user reads it. `path` is the settings file.
    pub fn message(&self, path: &Path) -> String {
        let path = path.display();
        match self {
            Self::Default { table, key, value } => format!(
                "{table} has no {key}, so Anyherd uses the default {value:?}. To set it, add \
                 this line under {table} in {path}: {key} = {value:?}"
            ),
            Self::Moved { from, to, line } => format!(
                "{from} is now {to}. Anyherd still reads the old one. To update {path}, delete \
                 the old line and set {to}: {line}"
            ),
        }
    }
}

/// Sends each warning to the application log, and returns the messages to show the user.
pub fn log_warnings(warnings: &[ConfigWarning], path: &Path) -> Vec<String> {
    let messages: Vec<String> = warnings.iter().map(|w| w.message(path)).collect();
    for message in &messages {
        tracing::warn!("{message}");
    }
    messages
}

/// One instance's values, with every required value set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendConfig {
    pub kind: String,
    pub url: String,
    pub api_version: String,
    pub key_file: Option<PathBuf>,
    /// Marks a profile that talks to the real instance. Switching to it in the TUI
    /// asks for the profile's name first.
    pub prod: bool,
}

/// A table as written in the file. Every value may be missing here; `resolve` decides
/// which ones are required.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawConfig {
    settings: RawSettings,
    backend: RawBackend,
    profiles: BTreeMap<String, RawBackend>,
}

/// `[settings]` without `version`, which `config_version` reads first.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct RawSettings {
    default_profile: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct RawBackend {
    kind: Option<String>,
    url: Option<String>,
    api_version: Option<String>,
    key_file: Option<PathBuf>,
    prod: Option<bool>,
}

/// The profile a command runs against, with what it needs to find its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selected {
    pub name: String,
    pub backend: BackendConfig,
    /// True for the profile used without `--profile`. Only it may take its key from
    /// `ANYHERD_API_KEY`.
    pub is_default: bool,
}

/// `load` without its warnings.
pub fn parse(text: &str) -> Result<Config> {
    Ok(load(text)?.config)
}

/// Reads the text of a settings file. It never writes to the file.
pub fn load(text: &str) -> Result<Loaded> {
    let mut table: toml::Table = toml::from_str(text).context("config.toml is not valid")?;
    // Before the typed read: a newer file may hold values this release cannot read.
    check_version(config_version(&table)?, CONFIG_VERSION.0)?;
    let mut warnings = apply_moves(&mut table, MOVES)?;
    let mut raw: RawConfig = table.try_into().context("config.toml is not valid")?;
    warnings.extend(fill_defaults(&mut raw.backend));
    let backend = resolve("[backend]", raw.backend.clone(), &RawBackend::default())?;
    let mut profiles = BTreeMap::new();
    for (name, profile) in raw.profiles {
        let section = format!("[profiles.{name}]");
        let resolved = resolve(&section, profile, &raw.backend)?;
        profiles.insert(name, resolved);
    }
    Ok(Loaded {
        config: Config {
            backend,
            default_profile: raw.settings.default_profile,
            profiles,
        },
        warnings,
    })
}

/// Sets the harmless defaults in `[backend]`, with a warning for each. Profiles inherit
/// them from there, so one missing value gives one warning.
fn fill_defaults(backend: &mut RawBackend) -> Vec<ConfigWarning> {
    let mut warnings = Vec::new();
    let mut fill = |slot: &mut Option<String>, key: &'static str, value: &str| {
        if slot.is_none() {
            *slot = Some(value.to_owned());
            warnings.push(ConfigWarning::Default {
                table: "[backend]".to_owned(),
                key,
                value: value.to_owned(),
            });
        }
    };
    fill(&mut backend.kind, "kind", DEFAULT_KIND);
    fill(&mut backend.api_version, "api_version", DEFAULT_API_VERSION);
    warnings
}

/// Sets each value from the table itself or, for `url`, `kind`, `api_version` and `prod`,
/// from `base` when the table leaves it out. `key_file` is never inherited. Fails naming
/// the table and the key when a required value is missing.
fn resolve(section: &str, own: RawBackend, base: &RawBackend) -> Result<BackendConfig> {
    let missing = |key: &str| anyhow!("{section} has no {key}. Add it to the config file.");
    let url = own.url.or_else(|| base.url.clone());
    let kind = own.kind.or_else(|| base.kind.clone());
    let api_version = own.api_version.or_else(|| base.api_version.clone());
    let prod = own.prod.or(base.prod);
    Ok(BackendConfig {
        kind: kind.ok_or_else(|| missing("kind"))?,
        url: url.ok_or_else(|| missing("url"))?,
        api_version: api_version.ok_or_else(|| missing("api_version"))?,
        key_file: own.key_file,
        prod: prod.ok_or_else(|| missing("prod"))?,
    })
}

pub fn validate(config: &Config) -> Result<()> {
    if config.backend.kind != "http" {
        bail!(
            "backend.kind = {:?} is not supported in this version (only \"http\")",
            config.backend.kind
        );
    }
    for (name, profile) in &config.profiles {
        validate_name(name)?;
        if profile.kind != "http" {
            bail!(
                "profiles.{name}.kind = {:?} is not supported in this version (only \"http\")",
                profile.kind
            );
        }
    }
    if let Some(name) = &config.default_profile {
        if name != DEFAULT_PROFILE && !config.profiles.contains_key(name) {
            bail!("default_profile = {name:?} names no [profiles.{name}] table");
        }
    }
    Ok(())
}

/// A profile name is used in a file name (`key_<name>`), so only letters, digits,
/// `-` and `_` are allowed. `default` is the `[backend]` table.
pub fn validate_name(name: &str) -> Result<()> {
    if name == DEFAULT_PROFILE {
        bail!("the profile name {DEFAULT_PROFILE:?} is reserved for [backend]");
    }
    let valid = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !valid {
        bail!("profile name {name:?} may use only letters, digits, '-' and '_'");
    }
    Ok(())
}

/// The names of all profiles: `default` first, then the others in name order.
pub fn profile_names(config: &Config) -> Vec<String> {
    std::iter::once(DEFAULT_PROFILE.to_owned())
        .chain(config.profiles.keys().cloned())
        .collect()
}

/// Chooses the profile for `name`, or the default one when `name` is `None`.
pub fn select(config: &Config, name: Option<&str>) -> Result<Selected> {
    let wanted = match name {
        Some(name) => name.to_owned(),
        None => config
            .default_profile
            .clone()
            .unwrap_or_else(|| DEFAULT_PROFILE.to_owned()),
    };
    let backend = if wanted == DEFAULT_PROFILE {
        config.backend.clone()
    } else {
        match config.profiles.get(&wanted) {
            Some(profile) => profile.clone(),
            None => bail!(
                "no profile named {wanted:?}. Known profiles: {}",
                profile_names(config).join(", ")
            ),
        }
    };
    let is_default = match &config.default_profile {
        Some(default) => *default == wanted,
        None => wanted == DEFAULT_PROFILE,
    };
    Ok(Selected {
        name: wanted,
        backend,
        is_default,
    })
}

/// `$XDG_CONFIG_HOME/anyherd/config.toml`, falling back to `~/.config`.
pub fn default_path(xdg_config_home: Option<&str>, home: Option<&Path>) -> Option<PathBuf> {
    anyherd_dir(xdg_config_home, home).map(|dir| dir.join("config.toml"))
}

/// The key file of a profile when `key_file` is unset: `key` for `default`, and
/// `key_<name>` for the others, next to the config.
pub fn default_key_path(
    name: &str,
    xdg_config_home: Option<&str>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    anyherd_dir(xdg_config_home, home).map(|dir| {
        if name == DEFAULT_PROFILE {
            dir.join("key")
        } else {
            dir.join(format!("key_{name}"))
        }
    })
}

fn anyherd_dir(xdg_config_home: Option<&str>, home: Option<&Path>) -> Option<PathBuf> {
    let base = match xdg_config_home.filter(|value| !value.is_empty()) {
        Some(value) => PathBuf::from(value),
        None => home?.join(".config"),
    };
    Some(base.join("anyherd"))
}

/// Expands a leading `~/` to the home directory.
pub fn expand_home(path: &Path, home: Option<&Path>) -> PathBuf {
    match (path.strip_prefix("~"), home) {
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path.to_path_buf(),
    }
}

/// The environment variable wins over the saved key. Blank values are ignored.
pub fn env_key(value: Option<String>) -> Option<String> {
    value.filter(|key| !key.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A complete `[backend]` table, with the URL given.
    fn backend_with_url(url: &str) -> String {
        format!(
            "[backend]\nkind = \"http\"\nurl = \"{url}\"\napi_version = \"2025-11-08\"\nprod = false\n"
        )
    }

    fn parsed(text: &str) -> Config {
        let config = parse(text).unwrap();
        validate(&config).unwrap();
        config
    }

    #[test]
    fn empty_file_is_an_error_naming_the_first_missing_value() {
        let error = parse("").unwrap_err().to_string();
        assert!(error.contains("[backend] has no url"), "{error}");
    }

    #[test]
    fn the_new_config_file_parses_and_sets_every_value() {
        let config = parsed(NEW_CONFIG);
        assert_eq!(config.backend.kind, "http");
        assert_eq!(config.backend.url, "http://127.0.0.1:31009");
        assert_eq!(config.backend.api_version, "2025-11-08");
        assert_eq!(config.backend.key_file, None);
        assert!(!config.backend.prod);
        assert_eq!(config.default_profile, None);
        assert!(config.profiles.is_empty());
    }

    #[test]
    fn a_missing_backend_value_is_named() {
        let text = "[backend]\nkind = \"http\"\nurl = \"http://a\"\n";
        let error = parse(text).unwrap_err().to_string();
        assert!(error.contains("[backend] has no prod"), "{error}");
    }

    /// `backend_with_url` without the line that sets `key`.
    fn backend_without(key: &str) -> String {
        backend_with_url("http://a")
            .lines()
            .filter(|line| !line.starts_with(key))
            .map(|line| format!("{line}\n"))
            .collect()
    }

    fn default_warning(key: &'static str, value: &str) -> ConfigWarning {
        ConfigWarning::Default {
            table: "[backend]".to_owned(),
            key,
            value: value.to_owned(),
        }
    }

    #[test]
    fn a_missing_api_version_loads_with_a_warning() {
        let loaded = load(&backend_without("api_version")).unwrap();
        assert_eq!(loaded.config.backend.api_version, "2025-11-08");
        assert_eq!(
            loaded.warnings,
            [default_warning("api_version", "2025-11-08")]
        );
    }

    #[test]
    fn a_missing_kind_loads_with_a_warning() {
        let loaded = load(&backend_without("kind")).unwrap();
        assert_eq!(loaded.config.backend.kind, "http");
        assert_eq!(loaded.warnings, [default_warning("kind", "http")]);
    }

    #[test]
    fn profiles_that_inherit_a_default_add_no_warning() {
        let text = format!(
            "{}\n[profiles.a]\nurl = \"http://b\"\n\n[profiles.b]\nurl = \"http://c\"\n",
            backend_without("api_version")
        );
        let loaded = load(&text).unwrap();
        assert_eq!(loaded.warnings.len(), 1, "{:?}", loaded.warnings);
        assert_eq!(loaded.config.profiles["a"].api_version, "2025-11-08");
        assert_eq!(loaded.config.profiles["b"].api_version, "2025-11-08");
    }

    #[test]
    fn a_profile_value_wins_over_the_default() {
        let text = format!(
            "{}\n[profiles.a]\napi_version = \"2024-01-01\"\n",
            backend_without("api_version")
        );
        let config = load(&text).unwrap().config;
        assert_eq!(config.profiles["a"].api_version, "2024-01-01");
        assert_eq!(config.backend.api_version, "2025-11-08");
    }

    #[test]
    fn a_missing_url_is_still_an_error() {
        let error = load(&backend_without("url")).unwrap_err().to_string();
        assert!(error.contains("[backend] has no url"), "{error}");
    }

    #[test]
    fn a_missing_prod_is_still_an_error() {
        let error = load(&backend_without("prod")).unwrap_err().to_string();
        assert!(error.contains("[backend] has no prod"), "{error}");
    }

    #[test]
    fn a_complete_file_has_no_warnings() {
        let sample = include_str!("../tests/settings/v0.2.1.toml");
        for text in [NEW_CONFIG, sample] {
            assert_eq!(load(text).unwrap().warnings, []);
        }
    }

    #[test]
    fn the_warning_names_everything() {
        let message =
            default_warning("api_version", "2025-11-08").message(Path::new("/cfg/config.toml"));
        assert_eq!(
            message,
            "[backend] has no api_version, so Anyherd uses the default \"2025-11-08\". \
             To set it, add this line under [backend] in /cfg/config.toml: \
             api_version = \"2025-11-08\""
        );
    }

    #[test]
    fn backend_table_and_unknown_tables_are_read() {
        let config = parse(
            r#"
            [backend]
            kind = "http"
            url = "http://127.0.0.1:31012"
            api_version = "2025-11-08"
            prod = false
            key_file = "~/.config/anyherd/key"

            [ui]
            theme = "dark"
            "#,
        )
        .unwrap();
        assert_eq!(config.backend.url, "http://127.0.0.1:31012");
        assert_eq!(config.backend.kind, "http");
        assert!(config.backend.key_file.is_some());
    }

    #[test]
    fn non_http_backend_is_rejected() {
        let config = parse(&backend_with_url("http://a").replace("\"http\"", "\"grpc\"")).unwrap();
        assert!(validate(&config).is_err());
    }

    #[test]
    fn profile_takes_kind_api_version_and_prod_from_backend() {
        let config = parsed(&format!(
            "{}\n[profiles.test]\nurl = \"http://127.0.0.1:31012\"\n",
            backend_with_url("http://127.0.0.1:31009")
        ));
        let test = &config.profiles["test"];
        assert_eq!(test.url, "http://127.0.0.1:31012");
        assert_eq!(test.kind, "http");
        assert_eq!(test.api_version, "2025-11-08");
        assert!(!test.prod);
    }

    #[test]
    fn profile_takes_the_backend_url_unless_it_sets_its_own() {
        let config = parsed(&format!(
            "{}\n[profiles.inherits]\nprod = true\n\n[profiles.own]\nurl = \"http://127.0.0.1:31012\"\n",
            backend_with_url("http://127.0.0.1:31009")
        ));
        assert_eq!(config.profiles["inherits"].url, "http://127.0.0.1:31009");
        assert!(config.profiles["inherits"].prod);
        assert_eq!(config.profiles["own"].url, "http://127.0.0.1:31012");
    }

    #[test]
    fn profile_url_is_required_when_backend_has_none() {
        // [backend] itself must set url, so a profile cannot inherit a missing one.
        let text = "[backend]\nkind = \"http\"\napi_version = \"2025-11-08\"\nprod = false\n\n[profiles.test]\nprod = true\n";
        let error = parse(text).unwrap_err().to_string();
        assert!(error.contains("[backend] has no url"), "{error}");
    }

    #[test]
    fn profiles_parse_with_the_prod_flag() {
        let config = parsed(&format!(
            "{}\n[profiles.test]\nurl = \"http://127.0.0.1:31012\"\n\n[profiles.prod]\nurl = \"http://127.0.0.1:31009\"\nprod = true\n",
            backend_with_url("http://127.0.0.1:31009")
        ));
        assert!(!config.profiles["test"].prod);
        assert!(config.profiles["prod"].prod);
        assert_eq!(profile_names(&config), ["default", "prod", "test"]);
    }

    #[test]
    fn no_profile_is_selected_by_default_but_backend_is_the_default() {
        let config = parsed(&backend_with_url("http://a"));
        let selected = select(&config, None).unwrap();
        assert_eq!(selected.name, DEFAULT_PROFILE);
        assert_eq!(selected.backend.url, "http://a");
        assert!(selected.is_default);
    }

    #[test]
    fn default_profile_names_the_profile_used_without_the_flag() {
        let config = parsed(&format!(
            "default_profile = \"test\"\n{}\n[profiles.test]\nurl = \"http://test\"\n",
            backend_with_url("http://a")
        ));
        let selected = select(&config, None).unwrap();
        assert_eq!(selected.name, "test");
        assert_eq!(selected.backend.url, "http://test");
        assert!(selected.is_default);
        // `[backend]` is still reachable by name, but it is no longer the default.
        let backend = select(&config, Some("default")).unwrap();
        assert!(!backend.is_default);
    }

    #[test]
    fn a_named_profile_is_not_the_default_unless_configured() {
        let config = parsed(&format!(
            "{}\n[profiles.prod]\nurl = \"http://prod\"\nprod = true\n",
            backend_with_url("http://a")
        ));
        let selected = select(&config, Some("prod")).unwrap();
        assert!(selected.backend.prod);
        assert!(!selected.is_default);
    }

    #[test]
    fn unknown_profile_lists_the_known_ones() {
        let config = parsed(&format!(
            "{}\n[profiles.test]\nurl = \"http://t\"\n",
            backend_with_url("http://a")
        ));
        let error = select(&config, Some("nope")).unwrap_err().to_string();
        assert!(error.contains("nope"));
        assert!(error.contains("default, test"));
    }

    #[test]
    fn profile_names_are_checked() {
        let base = backend_with_url("http://a");
        let check = |name: &str| {
            let config =
                parse(&format!("{base}\n[profiles.{name}]\nurl = \"http://x\"\n")).unwrap();
            validate(&config).is_err()
        };
        assert!(check("default"));
        assert!(check("\"a b\""));
        assert!(check("\"\""));
        assert!(!check("test-2_x"));
    }

    #[test]
    fn the_new_config_file_shows_where_default_profile_goes() {
        let text = NEW_CONFIG.replace("# default_profile = \"", "default_profile = \"");
        assert_ne!(text, NEW_CONFIG);
        let text = format!("{text}\n[profiles.test]\nurl = \"http://t\"\n");
        let loaded = load(&text).unwrap();
        assert_eq!(loaded.config.default_profile.as_deref(), Some("test"));
        assert_eq!(loaded.warnings, []);
    }

    #[test]
    fn default_profile_must_exist() {
        let base = backend_with_url("http://a");
        let gone = parse(&format!("default_profile = \"gone\"\n{base}")).unwrap();
        assert!(validate(&gone).is_err());
        let named_default = parse(&format!("default_profile = \"default\"\n{base}")).unwrap();
        assert!(validate(&named_default).is_ok());
    }

    #[test]
    fn xdg_config_home_takes_precedence() {
        let home = Path::new("/home/me");
        assert_eq!(
            default_path(Some("/xdg"), Some(home)).unwrap(),
            PathBuf::from("/xdg/anyherd/config.toml")
        );
        assert_eq!(
            default_path(None, Some(home)).unwrap(),
            PathBuf::from("/home/me/.config/anyherd/config.toml")
        );
        assert_eq!(default_path(Some(""), None), None);
    }

    #[test]
    fn default_key_sits_next_to_the_config_and_each_profile_has_its_own() {
        let home = Path::new("/home/me");
        assert_eq!(
            default_key_path("default", Some("/xdg"), Some(home)).unwrap(),
            PathBuf::from("/xdg/anyherd/key")
        );
        assert_eq!(
            default_key_path("default", None, Some(home)).unwrap(),
            PathBuf::from("/home/me/.config/anyherd/key")
        );
        assert_eq!(
            default_key_path("prod", Some("/xdg"), Some(home)).unwrap(),
            PathBuf::from("/xdg/anyherd/key_prod")
        );
    }

    #[test]
    fn tilde_is_expanded_only_at_the_start() {
        let home = Path::new("/home/me");
        assert_eq!(
            expand_home(Path::new("~/key"), Some(home)),
            PathBuf::from("/home/me/key")
        );
        assert_eq!(
            expand_home(Path::new("/abs/key"), Some(home)),
            PathBuf::from("/abs/key")
        );
    }

    #[test]
    fn blank_env_key_is_ignored() {
        assert_eq!(env_key(Some("abc".into())), Some("abc".into()));
        assert_eq!(env_key(Some("  ".into())), None);
        assert_eq!(env_key(None), None);
    }

    #[test]
    fn the_new_config_file_is_written_once_and_never_overwritten() {
        let dir = std::env::temp_dir().join(format!(
            "anyherd-config-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = dir.join("config.toml");
        assert!(create_if_missing(&path).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), NEW_CONFIG);
        std::fs::write(&path, "[backend]\nurl = \"http://mine\"\n").unwrap();
        assert!(!create_if_missing(&path).unwrap());
        assert!(std::fs::read_to_string(&path)
            .unwrap()
            .contains("http://mine"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
