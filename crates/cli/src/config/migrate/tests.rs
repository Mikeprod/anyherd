use std::cell::Cell;

use super::*;
use crate::config::CONFIG_VERSION;

const STEP: Step = Step {
    from: 1,
    last_release: "0.9.9",
    apply: |doc| {
        let backend = doc["backend"]
            .as_table_mut()
            .context("[backend] is not a table")?;
        let url = backend.remove("url").context("no url")?;
        backend.insert("address", url);
        Ok(())
    },
};
const OLD: &str = "\u{feff}# mine\r\n[backend] # here\r\nurl = \"http://a\"\r\n";

/// A folder with `config.toml` in it, deleted when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "anyherd-migrate-test-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("config.toml"), OLD).unwrap();
        Self(dir)
    }

    fn config(&self) -> PathBuf {
        self.0.join("config.toml")
    }

    fn read(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.join(name)).unwrap()
    }

    fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.0)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn assert_unchanged(&self) {
        assert_eq!(self.names(), ["config.toml"]);
        assert_eq!(self.read("config.toml"), OLD);
    }

    /// Runs the migration to version 2, with `answer` typed at the question.
    fn migrate(&self, answer: &str) -> Result<String> {
        let path = self.config();
        run(
            &path,
            OLD,
            &[STEP],
            2,
            |_| Ok(()),
            |planned| ask(planned, &path, answer.as_bytes(), Vec::new()),
        )
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn planned() -> Planned {
    plan(OLD, &[STEP], 2).unwrap().unwrap()
}

#[test]
fn a_current_file_is_not_planned() {
    let current = "[settings]\nversion = 2\n";
    assert!(plan(current, &[STEP], 2).unwrap().is_none());
    let text = run(
        Path::new("nowhere/config.toml"),
        current,
        &[STEP],
        2,
        |_| panic!("checked"),
        |_| panic!("asked"),
    );
    assert_eq!(text.unwrap(), current);
}

#[test]
fn a_newer_file_or_a_missing_step_is_an_error() {
    assert!(plan("[settings]\nversion = 3\n", &[STEP], 2).is_err());
    assert!(plan(OLD, &[], 2).is_err());
}

#[test]
fn an_approved_migration_keeps_a_copy_and_writes_the_new_file() {
    let folder = Folder::new("approved");
    let text = folder.migrate("m\n").unwrap();
    assert_eq!(folder.names(), ["config.toml", "config.toml.v1.bak"]);
    assert_eq!(folder.read("config.toml.v1.bak"), OLD);
    assert_eq!(folder.read("config.toml"), text);
    let table: toml::Table = toml::from_str(&text).unwrap();
    assert_eq!(config_version(&table).unwrap(), 2);
    assert_eq!(table["backend"]["address"].as_str(), Some("http://a"));
    assert!(text.contains("# mine"), "{text}");
    assert!(text.contains("# here"), "{text}");
}

#[test]
fn the_question_says_what_each_answer_does() {
    let mut shown = Vec::new();
    let approved = ask(
        &planned(),
        Path::new("/c.toml"),
        "m\n".as_bytes(),
        &mut shown,
    );
    assert!(approved.unwrap());
    let shown = String::from_utf8(shown).unwrap();
    assert!(
        shown.starts_with(
            "The settings file /c.toml has version 1. This Anyherd release needs version 2.\n\
             \x20 m  migrate the file and continue (recommended). The old file is kept as a copy.\n\
             \x20 k  keep the file and stop.\n"
        ),
        "{shown}"
    );
}

#[test]
fn a_refused_migration_changes_nothing() {
    let folder = Folder::new("refused");
    let error = folder.migrate("k\n").unwrap_err().to_string();
    assert!(error.contains("0.9.9"), "{error}");
    assert!(error.contains("The file was not changed."), "{error}");
    folder.assert_unchanged();
}

#[test]
fn no_answer_changes_nothing() {
    for answer in ["", "\n", "yes\n"] {
        let folder = Folder::new("no-answer");
        assert!(folder.migrate(answer).is_err(), "{answer:?}");
        folder.assert_unchanged();
    }
}

#[test]
fn an_existing_copy_is_never_overwritten() {
    let folder = Folder::new("copy");
    std::fs::write(folder.0.join("config.toml.v1.bak"), "earlier").unwrap();
    folder.migrate("m\n").unwrap();
    assert_eq!(folder.read("config.toml.v1.bak"), "earlier");
    assert_eq!(folder.read("config.toml.v1.2.bak"), OLD);
}

#[test]
fn a_result_that_does_not_load_is_not_written() {
    let folder = Folder::new("check");
    let asked = Cell::new(false);
    let error = run(
        &folder.config(),
        OLD,
        &[STEP],
        2,
        |_| bail!("bad value"),
        |_| {
            asked.set(true);
            Ok(true)
        },
    );
    let error = format!("{:#}", error.unwrap_err());
    assert!(error.contains("bad value"), "{error}");
    assert!(error.contains("0.9.9"), "{error}");
    assert!(!asked.get());
    folder.assert_unchanged();
}

#[test]
fn a_comment_beside_the_version_is_kept() {
    let text = format!("{OLD}\n[settings]\nversion = 1 # mine too\n");
    let planned = plan(&text, &[STEP], 2).unwrap().unwrap();
    assert!(
        planned.text.contains("version = 2 # mine too"),
        "{}",
        planned.text
    );
}

#[test]
fn a_temporary_file_of_another_run_is_not_deleted() {
    let folder = Folder::new("leftover");
    let name = format!("config.toml.tmp-{}", std::process::id());
    std::fs::write(folder.0.join(&name), "not ours").unwrap();
    assert!(folder.migrate("m\n").is_err());
    assert_eq!(folder.read(&name), "not ours");
    assert_eq!(folder.read("config.toml"), OLD);
}

#[test]
fn a_file_changed_during_the_question_is_not_replaced() {
    let folder = Folder::new("changed");
    std::fs::write(folder.config(), "# edited\n").unwrap();
    assert!(write(&folder.config(), OLD, &planned()).is_err());
    assert_eq!(folder.names(), ["config.toml"]);
    assert_eq!(folder.read("config.toml"), "# edited\n");
}

#[cfg(unix)]
#[test]
fn a_linked_file_stays_a_link() {
    let folder = Folder::new("link");
    let real = folder.0.join("real.toml");
    std::fs::rename(folder.config(), &real).unwrap();
    std::os::unix::fs::symlink(&real, folder.config()).unwrap();
    folder.migrate("m\n").unwrap();
    assert!(folder.config().is_symlink());
    assert!(folder.read("real.toml").contains("version = 2"));
}

#[test]
fn every_older_version_has_a_step() {
    let covered: Vec<i64> = STEPS.iter().map(|step| step.from).collect();
    let older: Vec<i64> = (1..CONFIG_VERSION.0).collect();
    assert_eq!(covered, older);
}
