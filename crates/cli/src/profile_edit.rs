//! Edits to `config.toml` for `anyterm profile add`, `default` and `remove`. These
//! functions take the file's text and return the new text, so they do no IO. `toml_edit`
//! keeps the comments and layout of everything the edit does not touch. Every result is
//! parsed and validated with the app's own rules before it is returned, so a write can
//! never leave a file the app refuses to start with.

use anyhow::{bail, Context, Result};
use toml_edit::{value, DocumentMut, Item, Table};

use crate::config::{self, DEFAULT_PROFILE};

/// A profile to add. `url` is written as given; `prod` only when true is written as
/// `prod = true`, and always as a plain value so the file says what it means.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProfile {
    pub name: String,
    pub url: String,
    pub prod: bool,
}

/// The text after a removal, and whether the removed profile was the default one.
#[derive(Debug, PartialEq, Eq)]
pub struct Removed {
    pub text: String,
    pub was_default: bool,
}

pub fn add(text: &str, new: &NewProfile) -> Result<String> {
    let mut doc = parse(text)?;
    if !doc.contains_key("profiles") {
        // Hide the `[profiles]` header when only `[profiles.<name>]` tables follow it.
        let mut table = Table::new();
        table.set_implicit(true);
        doc.insert("profiles", Item::Table(table));
    }
    let profiles = profiles_mut(&mut doc)?;
    if profiles.contains_key(&new.name) {
        bail!("a profile named {} already exists", new.name);
    }
    let mut table = Table::new();
    table.insert("url", value(new.url.as_str()));
    table.insert("prod", value(new.prod));
    profiles.insert(&new.name, Item::Table(table));
    checked(doc)
}

pub fn set_default(text: &str, name: &str) -> Result<String> {
    let mut doc = parse(text)?;
    doc.insert("default_profile", value(name));
    checked(doc)
}

/// Sets `prod` in an existing `[profiles.<name>]` table. `[backend]` is not a profile here,
/// so it is refused; its `prod` is edited in the file.
pub fn set_prod(text: &str, name: &str, prod: bool) -> Result<String> {
    if name == DEFAULT_PROFILE {
        bail!("the default profile is the [backend] table. Set its prod flag in config.toml");
    }
    let mut doc = parse(text)?;
    let table = doc
        .get_mut("profiles")
        .and_then(Item::as_table_mut)
        .and_then(|profiles| profiles.get_mut(name))
        .and_then(Item::as_table_mut);
    let Some(table) = table else {
        bail!("no profile named {name}");
    };
    table.insert("prod", value(prod));
    checked(doc)
}

pub fn remove(text: &str, name: &str) -> Result<Removed> {
    if name == DEFAULT_PROFILE {
        bail!("the default profile is the [backend] table, which cannot be removed. Edit it in config.toml");
    }
    let mut doc = parse(text)?;
    let removed = doc
        .get_mut("profiles")
        .and_then(Item::as_table_mut)
        .and_then(|profiles| profiles.remove(name));
    if removed.is_none() {
        bail!("no profile named {name}");
    }
    let was_default = doc.get("default_profile").and_then(Item::as_str) == Some(name);
    if was_default {
        // With no default_profile, the app uses [backend] again.
        doc.remove("default_profile");
    }
    Ok(Removed {
        text: checked(doc)?,
        was_default,
    })
}

fn parse(text: &str) -> Result<DocumentMut> {
    text.parse().context("config.toml is not valid")
}

fn profiles_mut(doc: &mut DocumentMut) -> Result<&mut Table> {
    doc["profiles"]
        .as_table_mut()
        .context("[profiles] in config.toml is not a table")
}

/// Returns the text if the app would accept it, and says why if not.
fn checked(doc: DocumentMut) -> Result<String> {
    let text = doc.to_string();
    let parsed = config::parse(&text)?;
    config::validate(&parsed)?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "# my anyterm config\n[backend]\nkind = \"http\"\nurl = \"http://127.0.0.1:31009\"\napi_version = \"2025-11-08\"\nprod = false\n\n[ui]\ntheme = \"dark\"\n";

    fn new(name: &str, prod: bool) -> NewProfile {
        NewProfile {
            name: name.to_owned(),
            url: "http://127.0.0.1:31012".to_owned(),
            prod,
        }
    }

    #[test]
    fn add_creates_the_table_and_keeps_the_comments_and_other_tables() {
        let text = add(BASE, &new("test", false)).unwrap();
        assert!(text.contains("# my anyterm config"), "{text}");
        assert!(text.contains("[ui]\ntheme = \"dark\""), "{text}");
        let parsed = config::parse(&text).unwrap();
        assert_eq!(parsed.profiles["test"].url, "http://127.0.0.1:31012");
        assert!(!parsed.profiles["test"].prod);
        assert!(
            !text.contains("[profiles]\n"),
            "the header stays implicit: {text}"
        );
    }

    #[test]
    fn add_writes_prod_when_asked() {
        let text = add(BASE, &new("prod", true)).unwrap();
        assert!(config::parse(&text).unwrap().profiles["prod"].prod);
    }

    #[test]
    fn add_refuses_a_name_that_exists() {
        let once = add(BASE, &new("test", false)).unwrap();
        let error = add(&once, &new("test", true)).unwrap_err().to_string();
        assert!(error.contains("already exists"), "{error}");
    }

    #[test]
    fn add_refuses_a_reserved_or_badly_named_profile_before_writing() {
        assert!(add(BASE, &new("default", false)).is_err());
        assert!(add(BASE, &new("a b", false)).is_err());
    }

    #[test]
    fn set_prod_marks_and_unmarks_an_existing_profile_only() {
        let added = add(BASE, &new("test", false)).unwrap();
        let marked = set_prod(&added, "test", true).unwrap();
        assert!(config::parse(&marked).unwrap().profiles["test"].prod);
        let unmarked = set_prod(&marked, "test", false).unwrap();
        assert!(!config::parse(&unmarked).unwrap().profiles["test"].prod);
        assert!(set_prod(&added, "nope", true).is_err());
        assert!(set_prod(&added, "default", true).is_err());
    }

    #[test]
    fn add_into_an_empty_file_is_refused_until_backend_is_set() {
        let error = add("", &new("test", false)).unwrap_err().to_string();
        assert!(error.contains("[backend] has no"), "{error}");
    }

    #[test]
    fn set_default_writes_the_key_and_refuses_an_unknown_profile() {
        let added = add(BASE, &new("test", false)).unwrap();
        let text = set_default(&added, "test").unwrap();
        assert_eq!(
            config::parse(&text).unwrap().default_profile.as_deref(),
            Some("test")
        );
        assert!(set_default(&added, "nope").is_err());
    }

    #[test]
    fn set_default_to_default_is_allowed() {
        let text = set_default(BASE, "default").unwrap();
        assert_eq!(
            config::parse(&text).unwrap().default_profile.as_deref(),
            Some("default")
        );
    }

    #[test]
    fn remove_drops_the_table_and_keeps_the_rest() {
        let added = add(BASE, &new("test", false)).unwrap();
        let removed = remove(&added, "test").unwrap();
        assert!(!removed.was_default);
        assert!(!removed.text.contains("31012"), "{}", removed.text);
        assert!(removed.text.contains("# my anyterm config"));
        assert!(config::parse(&removed.text).unwrap().profiles.is_empty());
    }

    #[test]
    fn removing_the_default_profile_clears_default_profile() {
        let added = add(BASE, &new("test", false)).unwrap();
        let chosen = set_default(&added, "test").unwrap();
        let removed = remove(&chosen, "test").unwrap();
        assert!(removed.was_default);
        assert_eq!(config::parse(&removed.text).unwrap().default_profile, None);
    }

    #[test]
    fn remove_refuses_backend_and_unknown_names() {
        assert!(remove(BASE, "default").is_err());
        let error = remove(BASE, "nope").unwrap_err().to_string();
        assert!(error.contains("no profile named nope"), "{error}");
    }
}
