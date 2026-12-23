use super::*;

use anyherd_core::plan::hold_out;

use std::collections::BTreeMap;

use anyherd_core::{ObjectId, SpaceId};

use super::screen::TargetChecks;

use crate::schema_flow::Held;

use crate::state::AppState;

use crate::update::Cmd;

/// Opens the copy for the review's plan, without the held objects, and asks the
/// target about duplicates. A plan that moves nothing closes the move with a
/// status line instead.
pub fn open(state: &mut AppState, held: &[Held]) -> Vec<Cmd> {
    let Some(review) = state.review.as_ref() else {
        return vec![];
    };
    let held_ids: Vec<ObjectId> = held.iter().map(|object| object.id.clone()).collect();
    let (plan, roots) = hold_out(review.plan(), &review.request().roots, &held_ids);
    let rows = review.rows();
    let labels = state.labels.clone();
    let name_of = |id: &ObjectId| match rows.iter().find(|row| &row.id == id) {
        Some(row) if !row.name.is_empty() => row.name.clone(),
        Some(_) => labels
            .get(id)
            .cloned()
            .unwrap_or_else(|| crate::state::UNTITLED.to_owned()),
        None => labels.get(id).cloned().unwrap_or_else(|| id.to_string()),
    };
    let (bin_names, bin_references) = bin_lists(review, &plan, name_of);
    let names = object_names(&rows, &labels);
    if plan.copy_count() == 0 {
        state.review = None;
        state.info =
            Some("nothing to copy: every object is held out or already in the target".to_owned());
        return vec![];
    }
    let source_name = space_name(state, &plan.source);
    let target_name = space_name(state, &plan.target);
    let cmd = Cmd::FindDuplicates {
        source: plan.source.clone(),
        target: plan.target.clone(),
        plan: plan.clone(),
        names: names.clone(),
    };
    state.copy = Some(CopyScreen {
        source: plan.source.clone(),
        target: plan.target.clone(),
        source_name,
        target_name,
        roots,
        action: None,
        plan,
        held: held.to_vec(),
        bin_names,
        bin_references,
        reused_files: Vec::new(),
        templates: Vec::new(),
        as_new: Vec::new(),
        defaults: Vec::new(),
        default_answers: Vec::new(),
        done: 0,
        names,
        stage: CopyStage::Checking,
    });
    vec![cmd]
}

/// The Bin objects the plan drops, and the references from moved objects to them, by name.
fn bin_lists(
    review: &crate::review::Review,
    plan: &anyherd_core::plan::Plan,
    name_of: impl Fn(&ObjectId) -> String,
) -> (Vec<String>, Vec<BinReference>) {
    let bin_names = plan.in_bin.iter().map(&name_of).collect();
    let bin_references = review
        .bin_references()
        .into_iter()
        .filter(|(from, _, _)| plan.to_move.contains(from))
        .map(|(from, to, via)| BinReference {
            from: name_of(&from),
            to: name_of(&to),
            via,
        })
        .collect();
    (bin_names, bin_references)
}

/// The names of the review's objects, for the copy's messages. An object with no name in
/// the review takes its label from the body, as the review shows it.
fn object_names(rows: &[crate::review::Row], labels: &BTreeMap<ObjectId, String>) -> ObjectNames {
    rows.iter()
        .map(|row| {
            let name = if row.name.is_empty() {
                labels.get(&row.id).cloned().unwrap_or_default()
            } else {
                row.name.clone()
            };
            (row.id.clone(), name)
        })
        .collect()
}

/// The duplicate check ended. Stale results, for a screen that is closed or
/// another target, are ignored. A failed check closes the copy: nothing was
/// written.
pub fn on_duplicates(
    state: &mut AppState,
    target: SpaceId,
    result: Result<TargetChecks, crate::update::ObjectFailure>,
) -> Vec<Cmd> {
    let Some(screen) = state.copy.as_mut() else {
        return vec![];
    };
    if screen.target != target || screen.stage != CopyStage::Checking {
        return vec![];
    }
    match result {
        Ok(checks) => {
            screen.reused_files = checks.reused_files;
            screen.templates = checks.templates;
            screen.defaults = checks.defaults;
            screen.stage = CopyStage::Ready {
                typed: String::new(),
                error: None,
                duplicates: checks.duplicates,
                confirmed: false,
                compare: false,
            };
        }
        Err(failure) => {
            state.copy = None;
            state.notice = Some(format!(
                "could not check the target for existing objects{}: {}. Nothing was copied.",
                state.on_object(failure.object.as_ref()),
                failure.text
            ));
        }
    }
    vec![]
}
