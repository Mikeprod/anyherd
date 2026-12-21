//! The move executor for objects (DESIGN.md section 7, steps 4, 7 and 8).
//!
//! Step 0 (types and properties) runs before this, through
//! `anyterm_backend::apply_schema_steps`. This module creates the copies, rewrites
//! their links to the copies, and verifies the target. It does not delete
//! anything here: step 9 (archiving the originals) is `delete.rs`, called only by
//! `run_and_delete` after verify. Templates are copied by `template_copy.rs`.
//!
//! Every record is appended to the journal before the write it describes.

use anyterm_backend::Backend;
use anyterm_core::plan::Plan;
use anyterm_core::ObjectId;

use crate::log::Record;
use crate::{collection_copy, file_copy, query_copy};
mod checks;
mod copy;
mod delete;
mod duplicates;
mod journal;
mod links;
mod lookup;
mod markdown_copy;
mod order;
mod recover;
mod template_copy;
#[cfg(test)]
mod tests;
mod types;
mod verify;

pub use checks::has_markdown_body;
use checks::{preflight, read_back_body, refuse_unconfirmed};
use copy::{copy_collections, copy_missing};
use delete::delete_sources;
pub use delete::{Deletion, SourceAction};
use duplicates::{existing_copy, same_file_in_target};
pub use duplicates::{find_duplicates, find_target_matches};
pub use journal::Journal;
use links::{placed_id, placement, property_placement, refer_kept, rewrite_links};
use lookup::{copy_of, copy_pairs, source_for, texts};
use markdown_copy::{
    body_token, copy_blocks, copy_markdown, file_links_placed, log_mentions, mention_target,
};
use order::{creation_order, expected_body};
use recover::{now_secs, recover};
use template_copy::{copy_templates, refuse_template_conflicts, set_template_defaults};
pub use template_copy::{
    find_default_conflicts, find_template_conflicts, identical_template, TemplateConflict,
    ValueDiff,
};
pub use types::Candidate;
pub use types::Copyable;
pub use types::DefaultConflict;
pub use types::DefaultDecision;
pub use types::Duplicate;
pub use types::ExecError;
use types::Placement;
pub use types::Report;
pub use types::ReusedFile;
pub use types::TargetMatches;
pub use types::TemplateData;
use verify::verify;

/// Runs the move. `records` holds what the log already has: empty for a new move,
/// or the earlier records of an interrupted one, whose copies are then skipped.
/// A copy that would duplicate an object already in the target is refused: use
/// `run_confirmed` with the sources the user agreed to copy anyway.
pub async fn run<B: Backend, J: Journal>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    roots: &[ObjectId],
    sources: &[Copyable],
    records: &[Record],
    started: u64,
) -> Result<Report, ExecError> {
    run_confirmed(
        backend,
        journal,
        plan,
        roots,
        sources,
        records,
        &[],
        started,
    )
    .await
}

/// `run`, with `confirmed`: the moved objects whose copies the user agreed to
/// make although the target has objects with their name and type.
#[allow(clippy::too_many_arguments)]
pub async fn run_confirmed<B: Backend, J: Journal>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    roots: &[ObjectId],
    sources: &[Copyable],
    records: &[Record],
    confirmed: &[ObjectId],
    started: u64,
) -> Result<Report, ExecError> {
    run_with_progress(
        backend,
        journal,
        plan,
        roots,
        sources,
        records,
        confirmed,
        started,
        &mut |_: usize, _: usize| {},
    )
    .await
}

/// `run_confirmed`, then the source deletion of step 9, as `action` says. The
/// deletion runs only after the run returned Ok, which happens only when verify
/// passed. `SourceAction::Keep` leaves the originals where they are. A moved default
/// that would replace the target's is refused: use `run_and_delete_decided`.
#[allow(clippy::too_many_arguments)]
pub async fn run_and_delete<B, J, P>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    roots: &[ObjectId],
    sources: &[Copyable],
    records: &[Record],
    confirmed: &[ObjectId],
    started: u64,
    action: SourceAction,
    progress: &mut P,
) -> Result<Report, ExecError>
where
    B: Backend,
    J: Journal,
    P: FnMut(usize, usize),
{
    run_and_delete_decided(
        backend,
        journal,
        plan,
        roots,
        sources,
        records,
        confirmed,
        &[],
        started,
        action,
        progress,
    )
    .await
}

/// `run_and_delete`, with the user's answers to the default templates that would
/// replace the target's default (`defaults`).
#[allow(clippy::too_many_arguments)]
pub async fn run_and_delete_decided<B, J, P>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    roots: &[ObjectId],
    sources: &[Copyable],
    records: &[Record],
    confirmed: &[ObjectId],
    defaults: &[DefaultDecision],
    started: u64,
    action: SourceAction,
    progress: &mut P,
) -> Result<Report, ExecError>
where
    B: Backend,
    J: Journal,
    P: FnMut(usize, usize),
{
    let mut report = run_decided(
        backend, journal, plan, roots, sources, records, confirmed, defaults, started, progress,
    )
    .await?;
    if action != SourceAction::Keep {
        let deletion = delete_sources(
            backend,
            journal,
            plan,
            sources,
            records,
            &report.copies,
            action,
        )
        .await?;
        report.deleted = deletion.deleted;
        report.kept = deletion.kept;
    }
    Ok(report)
}

/// `run_confirmed`, and `progress(done, total)` after each moved object is written
/// or reused. `total` is the number of moved objects; `done` counts the ones that
/// have a copy, so a resumed run starts above zero. Progress is reported before
/// the links are rewritten and the copies verified, which run once for all of them.
#[allow(clippy::too_many_arguments)]
pub async fn run_with_progress<B, J, P>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    roots: &[ObjectId],
    sources: &[Copyable],
    records: &[Record],
    confirmed: &[ObjectId],
    started: u64,
    progress: &mut P,
) -> Result<Report, ExecError>
where
    B: Backend,
    J: Journal,
    P: FnMut(usize, usize),
{
    run_decided(
        backend,
        journal,
        plan,
        roots,
        sources,
        records,
        confirmed,
        &[],
        started,
        progress,
    )
    .await
}

/// `run_with_progress`, with the user's answers to the default templates (`defaults`).
/// A moved default that would replace the target's default is refused unless it is
/// answered, before any write.
#[allow(clippy::too_many_arguments)]
pub async fn run_decided<B, J, P>(
    backend: &B,
    journal: &mut J,
    plan: &Plan,
    roots: &[ObjectId],
    sources: &[Copyable],
    records: &[Record],
    confirmed: &[ObjectId],
    defaults: &[DefaultDecision],
    started: u64,
    progress: &mut P,
) -> Result<Report, ExecError>
where
    B: Backend,
    J: Journal,
    P: FnMut(usize, usize),
{
    preflight(plan, sources)?;
    let mut copies = copy_pairs(records);
    // Before the duplicate check, so an adopted copy is not taken for a duplicate.
    let adopted = recover(backend, journal, plan, sources, records, &mut copies).await?;
    refuse_unconfirmed(backend, plan, sources, confirmed, &copies).await?;
    refuse_template_conflicts(backend, plan, sources, confirmed, defaults).await?;
    if records.is_empty() {
        journal.append(&Record::Plan {
            started,
            source: plan.source.to_string(),
            target: plan.target.to_string(),
            roots: texts(roots),
            to_move: texts(&plan.to_move),
        })?;
    }
    // Templates first, and their defaults, so every object's template exists (section 7, step 2).
    let (templates_made, templates_reused) = copy_templates(
        backend,
        journal,
        plan,
        sources,
        confirmed,
        &mut copies,
        progress,
    )
    .await?;
    set_template_defaults(backend, plan, sources, &copies, defaults).await?;
    let (copied, reused) = copy_missing(
        backend,
        journal,
        plan,
        sources,
        &mut copies,
        confirmed,
        progress,
    )
    .await?;
    let copied = copied + templates_made;
    let reused = reused + templates_reused;
    let collections_made =
        copy_collections(backend, journal, plan, sources, &mut copies, progress).await?;
    let (links_rewritten, links_dropped) =
        rewrite_links(backend, journal, plan, sources, &copies).await?;
    verify(backend, journal, plan, sources, &copies).await?;
    file_copy::verify(backend, plan, sources, &copies).await?;
    collection_copy::verify(backend, plan, sources, &copies).await?;
    query_copy::verify(backend, plan, sources, &copies).await?;
    Ok(Report {
        backup: None,
        copied: copied + collections_made,
        reused,
        adopted,
        links_rewritten,
        links_dropped,
        copies,
        deleted: Vec::new(),
        kept: Vec::new(),
    })
}
