//! The version of the settings file (ADR-0050). The file holds only the main version, in
//! `[settings]`. The minor version counts the changes that are not breaking, and lives
//! only here.

use anyhow::{bail, Context, Result};

/// The settings format this release reads, as (main, minor), so 1.0. A change that is not
/// breaking raises the minor number here and leaves the file alone. A breaking change
/// raises the main number.
pub const CONFIG_VERSION: (i64, i64) = (1, 0);

/// Reads `[settings].version`. A file without it has the 0.2.x format, which is version 1.
pub fn config_version(table: &toml::Table) -> Result<i64> {
    let Some(settings) = table.get("settings") else {
        return Ok(1);
    };
    let settings = settings
        .as_table()
        .context("settings in config.toml is not a table. Write it as [settings]")?;
    match settings.get("version") {
        None => Ok(1),
        Some(toml::Value::Integer(version)) if *version >= 1 => Ok(*version),
        Some(other) => bail!(
            "[settings] has version = {other}, which is not a whole number from 1. \
             Write it like this: version = 1"
        ),
    }
}

/// Fails unless the file has the version this release supports.
pub fn check_version(found: i64, supported: i64) -> Result<()> {
    let release = env!("CARGO_PKG_VERSION");
    if found > supported {
        bail!(
            "This settings file has version {found}, but Anyherd {release} supports version \
             {supported}. Use a newer Anyherd release. The file was not changed."
        );
    }
    if found < supported {
        bail!(
            "This settings file has version {found}, but Anyherd {release} needs version \
             {supported}. The file was not changed."
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{parse, NEW_CONFIG};

    fn table(text: &str) -> toml::Table {
        text.parse().unwrap()
    }

    #[test]
    fn a_file_without_version_is_version_1() {
        assert_eq!(config_version(&toml::Table::new()).unwrap(), 1);
        assert_eq!(config_version(&table("[settings]\n")).unwrap(), 1);
    }

    #[test]
    fn version_must_be_a_whole_number_from_1() {
        for bad in ["0", "-1", "1.2", "\"1\""] {
            let file = table(&format!("[settings]\nversion = {bad}\n"));
            let error = config_version(&file).unwrap_err().to_string();
            assert!(error.contains("version = 1"), "{bad}: {error}");
        }
    }

    #[test]
    fn a_newer_version_is_refused_before_its_values_are_read() {
        let error = parse("[settings]\nversion = 2\n[backend]\nurl = 3").unwrap_err();
        let error = format!("{error:#}");
        assert!(error.contains("has version 2"), "{error}");
        assert!(
            error.contains("supports version 1. Use a newer Anyherd release."),
            "{error}"
        );
        assert!(error.contains("The file was not changed."), "{error}");
        assert!(!error.contains("url"), "{error}");
    }

    #[test]
    fn an_older_version_is_refused_by_check_version() {
        assert!(check_version(1, 2).is_err());
        assert!(check_version(2, 2).is_ok());
    }

    #[test]
    fn a_file_with_windows_line_ends_and_a_bom_loads() {
        let text = format!("\u{feff}{}", NEW_CONFIG.replace('\n', "\r\n"));
        assert_eq!(parse(&text).unwrap(), parse(NEW_CONFIG).unwrap());
    }

    #[test]
    fn the_new_config_file_sets_the_current_version() {
        assert_eq!(
            config_version(&table(NEW_CONFIG)).unwrap(),
            CONFIG_VERSION.0
        );
        let version = NEW_CONFIG.find("\nversion = 1\n").unwrap();
        assert!(version < NEW_CONFIG.find("\n[backend]\n").unwrap());
    }
}
