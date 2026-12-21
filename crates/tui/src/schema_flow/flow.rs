use super::*;

use anyterm_core::SpaceId;

use crate::copy_flow;

use crate::state::AppState;

use crate::update::Cmd;

/// Enter in the review. Opens the approval and asks for the steps of every type
/// the move would create objects of. Does nothing while a row is undecided.
pub fn open(state: &mut AppState) -> Vec<Cmd> {
    let Some(review) = state.review.as_ref() else {
        return vec![];
    };
    if review.counts().pending > 0 {
        state.notice = Some("decide every undecided row before the move can continue".to_owned());
        return vec![];
    }
    let type_keys = review.moved_type_keys();
    if type_keys.is_empty() {
        state.notice = Some("nothing to move: every object is already in the target".to_owned());
        return vec![];
    }
    let source = review.plan().source.clone();
    let target = review.request().target.clone();
    state.schema = Some(SchemaScreen {
        source: source.clone(),
        target: target.clone(),
        stage: Stage::Loading,
    });
    vec![Cmd::LoadSchema {
        source,
        target,
        type_keys,
    }]
}

/// The plans came back. Stale replies, for a screen that is closed or another
/// target, are ignored. With nothing to create, the approval is skipped and the
/// copy opens; otherwise the approval shows the plans.
pub fn on_loaded(state: &mut AppState, target: SpaceId, types: Vec<TypeSteps>) -> Vec<Cmd> {
    let Some(screen) = state.schema.as_mut() else {
        return vec![];
    };
    if screen.target != target || screen.stage != Stage::Loading {
        return vec![];
    }
    if creation_count(&types) == 0 {
        let held = state
            .review
            .as_ref()
            .map(|review| held_objects(review, &types))
            .unwrap_or_default();
        return open_copy_without_creations(state, &held);
    }
    screen.stage = Stage::Ready {
        types,
        typed: String::new(),
        approved: 0,
        error: None,
    };
    vec![]
}

/// Closes the approval and opens the copy, for a move that creates nothing. The
/// held objects are kept out of the copy, as after the creations.
pub(super) fn open_copy_without_creations(state: &mut AppState, held: &[Held]) -> Vec<Cmd> {
    state.schema = None;
    copy_flow::open(state, held)
}

/// The creations finished. On success the copy opens on the same plan, without the
/// held objects. On failure the plan may be half done, so the move is closed and
/// the user plans again.
pub fn on_applied(
    state: &mut AppState,
    target: SpaceId,
    total: usize,
    result: Result<(), String>,
) -> Vec<Cmd> {
    let Some(screen) = state.schema.as_ref() else {
        return vec![];
    };
    let Stage::Applying { held, .. } = &screen.stage else {
        return vec![];
    };
    if screen.target != target {
        return vec![];
    }
    let held = held.clone();
    state.schema = None;
    match result {
        Ok(()) => {
            state.info = Some(format!("created {total} in the target"));
            copy_flow::open(state, &held)
        }
        Err(error) => {
            state.review = None;
            state.notice = Some(format!(
                "creating in the target stopped: {error}. Open the move again to plan what is left"
            ));
            vec![]
        }
    }
}
