//! `anyherd move`: the plan of a move, printed with `--dry-run`, or the move
//! itself. The plan is the one the review gives when every dependency is accepted
//! as Move. The move runs the same copy as the TUI (`anyherd_move::copy_run::copy_objects`),
//! so the backup is taken before the first write. The command line refuses what
//! it cannot answer: duplicates in the target and types to create (DESIGN.md
//! section 5).

use std::collections::BTreeMap;
use std::io::Read;

use anyherd_backend::Backend;
use anyherd_move::{Report as ExecReport, SourceAction};
use anyhow::{bail, Context, Result};

mod ids;
mod plan;
mod report;
mod schema;
#[cfg(test)]
mod tests;

#[cfg(test)]
use plan::resolve_space;
pub use plan::{prepare, Prepared};
use report::count_of;
pub(crate) use report::moves_table;
pub use report::{format, DuplicateLine, HeldLine, MoveLine, Report, ReusedLine};

/// Reads the text of `--ids-file`: the file, or stdin for `-`.
pub fn read_ids_file(path: &str) -> Result<String> {
    if path == "-" {
        let mut text = String::new();
        std::io::stdin()
            .read_to_string(&mut text)
            .context("cannot read the ids from stdin")?;
        return Ok(text);
    }
    std::fs::read_to_string(path).with_context(|| format!("cannot read the ids file {path}"))
}

/// Refuses a dry run that is not asked for. `run` prints the plan only.
pub fn require_dry_run(dry_run: bool) -> Result<()> {
    if dry_run {
        Ok(())
    } else {
        bail!("the plan is printed only with --dry-run; add --dry-run, or give --confirm N to run the move")
    }
}

/// Runs the dry run. It refuses without `--dry-run`, before any read. `file` is
/// the text of `--ids-file`, if one was given.
pub async fn run<B: Backend>(
    backend: &B,
    from: &str,
    to: &str,
    ids: &[String],
    file: Option<&str>,
    dry_run: bool,
) -> Result<Report> {
    require_dry_run(dry_run)?;
    Ok(prepare(backend, from, to, ids, file).await?.report)
}

/// The names of the moved objects, by id, for the messages of a failed run.
fn move_names(moves: &[report::MoveLine]) -> BTreeMap<anyherd_core::ObjectId, String> {
    moves
        .iter()
        .map(|line| {
            (
                anyherd_core::ObjectId::new(line.id.clone()),
                line.name.clone(),
            )
        })
        .collect()
}

/// Runs the move with the dry run's plan. It writes only after `confirm` equals
/// the number of objects to move, and refuses what the command line cannot
/// answer: duplicates in the target, and types the target must create first.
pub async fn execute<B: Backend>(
    backend: &B,
    from: &str,
    to: &str,
    ids: &[String],
    file: Option<&str>,
    permanent: bool,
    confirm: Option<usize>,
) -> Result<String> {
    let prepared = prepare(backend, from, to, ids, file).await?;
    refuse_unanswered(&prepared)?;
    let count = prepared.plan.to_move.len();
    if count == 0 {
        bail!("nothing to move: every object is already in the target, held out, or in the Bin");
    }
    if confirm != Some(count) {
        let what = if permanent {
            "delete the originals for good"
        } else {
            "archive the originals into the source Bin"
        };
        let mut message = format!(
            "this copies {count} objects into \"{}\" and will {what}. Add --confirm {count} to run it. The objects:",
            prepared.report.target
        );
        for line in moves_table(&prepared.report.moves, false) {
            message.push('\n');
            message.push_str(&line);
        }
        bail!("{message}");
    }
    let action = if permanent {
        SourceAction::Permanent
    } else {
        SourceAction::Bin
    };
    let started = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs();
    let names = move_names(&prepared.report.moves);
    let (log, result) = anyherd_move::copy_run::copy_objects(
        backend,
        &prepared.source,
        &prepared.plan,
        &prepared.roots,
        &[],
        &names,
        started,
        action,
        &mut |_: usize, _: usize| {},
    )
    .await;
    match result {
        Ok(report) => Ok(execution_text(
            &prepared.report,
            count,
            &report,
            &log,
            permanent,
        )),
        Err(error) if log.is_empty() => bail!("the move stopped: {error}."),
        Err(error) => bail!("the move stopped: {error}. The move log is at {log}."),
    }
}

/// Refuses the move when it needs an answer the command line cannot give.
fn refuse_unanswered(prepared: &Prepared) -> Result<()> {
    if !prepared.duplicates.is_empty() {
        bail!(
            "{} moved objects already have a copy in the target (same name and type). Move them from the TUI, which asks.",
            prepared.duplicates.len()
        );
    }
    if !prepared.report.schema.is_empty() {
        bail!(
            "the target must create {} schema steps first. The command line does not create types: run this move from the TUI.",
            prepared.report.schema.len()
        );
    }
    Ok(())
}

/// What the move did, for the command line's output. `planned` is the number of
/// objects the dry run said the move would copy.
fn execution_text(
    plan: &Report,
    planned: usize,
    done: &ExecReport,
    log: &str,
    permanent: bool,
) -> String {
    let reused = if done.reused > 0 {
        format!(", {} already in the target", done.reused)
    } else {
        String::new()
    };
    let mut lines = vec![format!(
        "Moved {} of {} from \"{}\" to \"{}\"{reused}.",
        done.copied,
        count_of(planned, "object"),
        plan.source,
        plan.target
    )];
    lines.push(format!(
        "Links: {} rewritten, {} kept as plain text.",
        done.links_rewritten, done.links_dropped
    ));
    if !done.deleted.is_empty() {
        let originals = count_of(done.deleted.len(), "original");
        lines.push(if permanent {
            format!("Deleted {originals} for good.")
        } else {
            format!(
                "Archived {originals} into the source Bin; restore them from the app if needed."
            )
        });
    }
    if !done.kept.is_empty() {
        let pronoun = if done.kept.len() == 1 { "it" } else { "them" };
        lines.push(format!(
            "Kept {} (an object outside the move still links to {pronoun}).",
            count_of(done.kept.len(), "original")
        ));
    }
    lines.push(format!("Move log: {log}"));
    if let Some(backup) = &done.backup {
        lines.push(format!("Backup: {}", backup.display()));
    }
    lines.join("\n")
}
