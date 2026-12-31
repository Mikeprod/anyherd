//! Moves a settings file from an older version to the one this release reads, with the
//! user's approval and after a copy (ADR-0050). `plan` is pure. `write` never changes the
//! old settings until the new file is complete, so a failure leaves them in place.

use std::fs::{self, OpenOptions};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use toml_edit::{DocumentMut, Item, Table};

use super::version::{check_version, config_version};
use crate::profile_edit::set_value;

/// One breaking change of the format: from version `from` to the next one.
pub struct Step {
    pub from: i64,
    /// The last Anyherd release that supports version `from`.
    pub last_release: &'static str,
    pub apply: fn(&mut DocumentMut) -> Result<()>,
}

/// One step for each main version below `CONFIG_VERSION`, in order.
pub const STEPS: &[Step] = &[];

/// A migration that is worked out and not written yet.
#[derive(Debug)]
pub struct Planned {
    pub from: i64,
    pub to: i64,
    /// The last Anyherd release that supports version `from`.
    pub last_release: &'static str,
    /// The migrated settings.
    pub text: String,
}

impl Planned {
    fn versions(&self, path: &Path) -> String {
        format!(
            "The settings file {} has version {}. This Anyherd release needs version {}.",
            path.display(),
            self.from,
            self.to
        )
    }

    /// Ends every message that stops Anyherd before the file is replaced.
    fn unchanged(&self) -> String {
        format!(
            "The file was not changed. Anyherd {} is the last release that supports version {}.",
            self.last_release, self.from
        )
    }
}

/// Works out the migration to `target`. `None` when the file already has that version.
pub fn plan(text: &str, steps: &[Step], target: i64) -> Result<Option<Planned>> {
    let table: toml::Table = toml::from_str(text).context("config.toml is not valid")?;
    let from = config_version(&table)?;
    if from >= target {
        check_version(from, target)?;
        return Ok(None);
    }
    let mut doc: DocumentMut = text.parse().context("config.toml is not valid")?;
    let mut last_release = None;
    for version in from..target {
        let Some(step) = steps.iter().find(|step| step.from == version) else {
            return Err(check_version(from, target)
                .err()
                .unwrap_or_else(|| anyhow!("no migration from version {version}")));
        };
        (step.apply)(&mut doc)
            .with_context(|| format!("cannot migrate the settings from version {version}"))?;
        last_release.get_or_insert(step.last_release);
    }
    set_version(&mut doc, target)?;
    Ok(last_release.map(|last_release| Planned {
        from,
        to: target,
        last_release,
        text: doc.to_string(),
    }))
}

fn set_version(doc: &mut DocumentMut, version: i64) -> Result<()> {
    let settings = doc
        .entry("settings")
        .or_insert_with(|| Item::Table(Table::new()))
        .as_table_like_mut()
        .context("[settings] in config.toml is not a table")?;
    set_value(settings, "version", version);
    Ok(())
}

/// Asks for approval. True only for the answer `m`. An empty answer or the end of the
/// input is false.
pub fn ask(
    planned: &Planned,
    path: &Path,
    mut input: impl BufRead,
    mut output: impl Write,
) -> Result<bool> {
    writeln!(output, "{}", planned.versions(path))?;
    writeln!(
        output,
        "  m  migrate the file and continue (recommended). The old file is kept as a copy."
    )?;
    writeln!(output, "  k  keep the file and stop.")?;
    write!(output, "m or k: ")?;
    output.flush()?;
    let mut answer = String::new();
    input.read_line(&mut answer)?;
    Ok(answer.trim() == "m")
}

/// Writes the copy of the old file, then the new file. Returns the path of the copy.
/// `old` is the text the migration was planned from: if the file no longer holds it,
/// nothing is written.
pub fn write(path: &Path, old: &str, planned: &Planned) -> Result<PathBuf> {
    // Replace the file a link points to, not the link.
    let target = if path.is_symlink() {
        fs::canonicalize(path)?
    } else {
        path.to_path_buf()
    };
    if fs::read_to_string(&target)? != old {
        bail!("{} changed in the meantime", path.display());
    }
    let copy = write_copy(&target, old, planned)?;
    let new = with_suffix(&target, &format!("tmp-{}", std::process::id()));
    write_new(&new, &planned.text, &target)
        .and_then(|()| {
            fs::rename(&new, &target).inspect_err(|_| {
                let _ = fs::remove_file(&new);
            })
        })
        .with_context(|| format!("cannot write {}", target.display()))?;
    Ok(copy)
}

/// Writes `config.toml.v1.bak`, or `config.toml.v1.2.bak` and so on when that is taken.
fn write_copy(target: &Path, old: &str, planned: &Planned) -> Result<PathBuf> {
    let mut number = 1;
    loop {
        let suffix = match number {
            1 => format!("v{}.bak", planned.from),
            _ => format!("v{}.{number}.bak", planned.from),
        };
        let copy = with_suffix(target, &suffix);
        match write_new(&copy, old, target) {
            Ok(()) => return Ok(copy),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => number += 1,
            Err(error) => {
                return Err(error).with_context(|| format!("cannot write {}", copy.display()))
            }
        }
    }
}

/// Creates `path`, which must not exist, with the permissions of `like`. If it cannot be
/// completed, it is removed: half a copy must not look like a good one.
fn write_new(path: &Path, text: &str, like: &Path) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    let written = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| fs::set_permissions(path, fs::metadata(like)?.permissions()));
    drop(file);
    written.inspect_err(|_| {
        let _ = fs::remove_file(path);
    })
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

/// Plans, checks, asks and writes. Returns the text to load: `text` itself when no
/// migration is needed. `check` must accept the new settings before the user is asked.
pub fn run(
    path: &Path,
    text: &str,
    steps: &[Step],
    target: i64,
    check: impl Fn(&str) -> Result<()>,
    approve: impl FnOnce(&Planned) -> Result<bool>,
) -> Result<String> {
    let Some(planned) = plan(text, steps, target)? else {
        return Ok(text.to_owned());
    };
    check(&planned.text).with_context(|| {
        let unchanged = planned.unchanged();
        format!("the migrated settings would not load. {unchanged}")
    })?;
    if !approve(&planned)? {
        bail!("{} {}", planned.versions(path), planned.unchanged());
    }
    let copy = write(path, text, &planned).with_context(|| {
        let unchanged = planned.unchanged();
        format!("cannot migrate the settings. {unchanged}")
    })?;
    let (from, to) = (planned.from, planned.to);
    let copy = copy.display();
    tracing::info!(
        "migrated {} from version {from} to {to}, copy: {copy}",
        path.display()
    );
    eprintln!("Migrated the settings file to version {to}. The old file is kept as {copy}.");
    Ok(planned.text)
}

#[cfg(test)]
mod tests;
