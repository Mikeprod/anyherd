//! Settings that were renamed or moved. Anyherd still reads the old name or place, with a
//! warning that gives the new one (ADR-0050).

use anyhow::{bail, Result};
use toml::{Table, Value};

use super::ConfigWarning;

/// A setting that has a new name or place. Each place is (table, key). `""` is the top
/// level. When both tables are `"backend"`, every `[profiles.<name>]` is covered too. A
/// warning shows the value, so a setting that holds a secret must not be listed.
pub struct Moved {
    pub from: (&'static str, &'static str),
    pub to: (&'static str, &'static str),
}

pub const MOVES: &[Moved] = &[Moved {
    from: ("", "default_profile"),
    to: ("settings", "default_profile"),
}];

/// Moves each old setting in `table` to its new place, with a warning for each one. Fails
/// when the old and the new place hold different values: choosing one could reach the
/// wrong Anytype instance.
pub fn apply_moves(table: &mut Table, moves: &[Moved]) -> Result<Vec<ConfigWarning>> {
    let mut warnings = Vec::new();
    for moved in moves {
        for (from, to) in tables_of(table, moved) {
            warnings.extend(apply_one(table, (&from, moved.from.1), (&to, moved.to.1))?);
        }
    }
    Ok(warnings)
}

/// The path of a table from the top of the file. Empty is the top level.
type TablePath = Vec<String>;

/// The old and the new table of `moved`, once for each table it covers.
fn tables_of(table: &Table, moved: &Moved) -> Vec<(TablePath, TablePath)> {
    let path = |name: &str| match name {
        "" => TablePath::new(),
        name => vec![name.to_owned()],
    };
    let mut pairs = vec![(path(moved.from.0), path(moved.to.0))];
    if moved.from.0 == "backend" && moved.to.0 == "backend" {
        let profiles = table.get("profiles").and_then(Value::as_table);
        for name in profiles.into_iter().flat_map(Table::keys) {
            let profile = vec!["profiles".to_owned(), name.clone()];
            pairs.push((profile.clone(), profile));
        }
    }
    pairs
}

fn apply_one(
    table: &mut Table,
    from: (&TablePath, &str),
    to: (&TablePath, &str),
) -> Result<Option<ConfigWarning>> {
    let Some(value) = find(table, from.0).and_then(|old| old.remove(from.1)) else {
        return Ok(None);
    };
    let (old, new) = (place(from), place(to));
    if let [name] = to.0.as_slice() {
        table
            .entry(name.as_str())
            .or_insert_with(|| Value::Table(Table::new()));
    }
    let Some(target) = find(table, to.0) else {
        bail!(
            "{old} is now {new}, but [{}] is not a table",
            to.0.join(".")
        );
    };
    match target.get(to.1) {
        Some(current) if *current != value => bail!(
            "the file has both {old} ({value}) and {new} ({current}), with different values. \
             Keep only {new}"
        ),
        _ => {}
    }
    let line = format!("{} = {value}", to.1);
    target.insert(to.1.to_owned(), value);
    Ok(Some(ConfigWarning::Moved {
        from: old,
        to: new,
        line,
    }))
}

fn find<'a>(table: &'a mut Table, path: &TablePath) -> Option<&'a mut Table> {
    path.iter()
        .try_fold(table, |table, name| table.get_mut(name)?.as_table_mut())
}

/// A setting and its place, as the messages name it.
fn place((table, key): (&TablePath, &str)) -> String {
    if table.is_empty() {
        format!("{key} at the top of the file")
    } else {
        format!("{key} in [{}]", table.join("."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{load, select};

    const RENAME: &[Moved] = &[Moved {
        from: ("backend", "address"),
        to: ("backend", "url"),
    }];

    const BACKEND: &str =
        "[backend]\nkind = \"http\"\nurl = \"http://a\"\napi_version = \"2025-11-08\"\nprod = false\n\n[profiles.test]\nurl = \"http://test\"\n";

    fn table(text: &str) -> toml::Table {
        text.parse().unwrap()
    }

    fn message(warning: &ConfigWarning) -> String {
        warning.message(std::path::Path::new("/cfg/config.toml"))
    }

    #[test]
    fn an_old_name_is_read_with_a_warning() {
        let mut file = table("[backend]\naddress = \"http://a\"\n");
        let warnings = apply_moves(&mut file, RENAME).unwrap();
        assert_eq!(file, table("[backend]\nurl = \"http://a\"\n"));
        assert_eq!(warnings.len(), 1);
        let text = message(&warnings[0]);
        assert!(text.contains("address in [backend]"), "{text}");
        assert!(text.contains("url in [backend]"), "{text}");
        assert!(text.contains("url = \"http://a\""), "{text}");
        assert!(text.contains("/cfg/config.toml"), "{text}");
    }

    #[test]
    fn an_old_name_in_a_profile_names_that_profile() {
        let mut file = table("[backend]\nurl = \"http://a\"\n[profiles.test]\naddress = \"b\"\n");
        let warnings = apply_moves(&mut file, RENAME).unwrap();
        assert_eq!(file["profiles"]["test"]["url"].as_str(), Some("b"));
        assert_eq!(warnings.len(), 1);
        let text = message(&warnings[0]);
        assert!(text.contains("[profiles.test]"), "{text}");
        assert!(!text.contains("[backend]"), "{text}");
    }

    #[test]
    fn both_names_with_different_values_is_an_error() {
        let mut file = table("[backend]\naddress = \"http://a\"\nurl = \"http://b\"\n");
        let error = apply_moves(&mut file, RENAME).unwrap_err().to_string();
        assert!(error.contains("address in [backend]"), "{error}");
        assert!(error.contains("url in [backend]"), "{error}");

        let text = format!(
            "default_profile = \"test\"\n[settings]\ndefault_profile = \"default\"\n{BACKEND}"
        );
        let error = load(&text).unwrap_err().to_string();
        assert!(error.contains("default_profile at the top"), "{error}");
        assert!(error.contains("default_profile in [settings]"), "{error}");
    }

    #[test]
    fn both_names_with_the_same_value_loads_with_a_warning() {
        let mut file = table("[backend]\naddress = \"http://a\"\nurl = \"http://a\"\n");
        let warnings = apply_moves(&mut file, RENAME).unwrap();
        assert_eq!(file, table("[backend]\nurl = \"http://a\"\n"));
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn a_default_profile_at_the_top_still_works() {
        let loaded = load(&format!("default_profile = \"test\"\n{BACKEND}")).unwrap();
        assert_eq!(select(&loaded.config, None).unwrap().name, "test");
        assert_eq!(loaded.warnings.len(), 1);
        let text = message(&loaded.warnings[0]);
        assert!(text.contains("[settings]"), "{text}");
        assert!(text.contains("default_profile = \"test\""), "{text}");
    }

    #[test]
    fn a_default_profile_in_settings_has_no_warning() {
        let settings = "[settings]\ndefault_profile = \"test\"\n";
        for text in [
            format!("{settings}{BACKEND}"),
            format!("{BACKEND}{settings}"),
        ] {
            let loaded = load(&text).unwrap();
            assert_eq!(select(&loaded.config, None).unwrap().name, "test");
            assert_eq!(loaded.warnings, []);
        }
    }
}
