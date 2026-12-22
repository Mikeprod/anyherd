//! Move review (DESIGN.md section 7, step 3). Pure: the caller fills the graph
//! with the objects it has read, and nothing here touches the backend.
//!
//! The user answers Move, Reference or Drop for each dependency. Each answer
//! re-plans, so a Move can reveal the next layer of dependencies.

use anyherd_core::plan::{Decision, Decisions, Graph, MissingPolicy, Plan, Request, Via};
use std::collections::{BTreeMap, BTreeSet};

use anyherd_core::{ObjectId, SpaceId};

mod decide;
mod fetch;
mod keys;
mod planning;
mod rows;
#[cfg(test)]
mod tests;

pub use keys::on_key;

/// Shown when a Reference is asked for a dependency that a property link names: only a
/// mention or a body link may keep a reference (`docs/DESIGN.md` section 7, step 2).
pub const NOT_A_MENTION: &str =
    "only a mention or a body link can keep a reference; choose Move or Drop for a property link";

/// Shown when Move is asked for an object the source space could not answer. Such an
/// object cannot be read, so it cannot be copied: it keeps its mention as a Reference.
pub const UNREADABLE_MOVE: &str =
    "this object cannot be read in the source space, so it cannot move; choose Reference or Drop";

/// The review in progress. Opened from a selection and a target space.
#[derive(Debug, Clone, PartialEq)]
pub struct Review {
    request: Request,
    graph: Graph,
    decisions: Decisions,
    policy: MissingPolicy,
    plan: Plan,
    cursor: usize,
    /// For each dependency the planner has listed: whether it may keep a Reference.
    /// Kept after the row is answered, so the answer can still be checked.
    reference_ok: BTreeMap<ObjectId, bool>,
    /// For each dependency the planner has listed: how the moved objects link to it.
    /// Kept after the row is answered, like `reference_ok`.
    vias: BTreeMap<ObjectId, Vec<Via>>,
    /// Dependencies the source space could not answer. They cannot be read, so they
    /// cannot be moved: only Reference or Drop may be chosen for them.
    unreadable: BTreeSet<ObjectId>,
    /// Templates the target already has identical, by source id: the target's template
    /// the copy reuses. They are planned as reused and have no row (`Plan::reused`).
    reuse: BTreeMap<ObjectId, ObjectId>,
    /// Dependencies a read has been asked for after an answer, and not yet answered.
    /// Each is asked for once, so a read in flight is not repeated.
    fetching: BTreeSet<ObjectId>,
    /// For each dependency the planner has listed: the object that first links to it.
    /// Kept after the row is answered, like `vias`.
    referenced_by: BTreeMap<ObjectId, ObjectId>,
}

/// One dependency on screen: either undecided, or decided Reference or Drop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub id: ObjectId,
    pub space: SpaceId,
    /// The name to show. Empty when the object has none, and then the id is shown.
    pub name: String,
    pub type_key: String,
    /// The user's answer, or `None` while undecided.
    pub decision: Option<Decision>,
    /// The planner's suggestion: Move for every dependency, except a template, which the
    /// user decides (`None`). Reference is never suggested (`docs/OPEN-QUESTIONS.md`, question 9).
    pub suggested: Option<Decision>,
    /// A selected object the move starts from. `u` unselects it.
    pub root: bool,
    /// Whether Reference may be chosen for this row: a mention or a body link may keep
    /// one; a property link may not.
    pub may_reference: bool,
    /// Whether Move may be chosen for this row. False when the source could not read it.
    pub may_move: bool,
    /// The object is already in the target and stays there. It is shown for information
    /// only: it has no answer, and nothing it does can change the move.
    pub in_target: bool,
    /// How the moved objects link to this row, for the reason shown on screen.
    pub via: Vec<Via>,
    /// The name of the object that first links to this row, for the reason on screen.
    /// None for a selected object, which the user chose.
    pub linked_from: Option<String>,
}

/// Totals shown above the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub to_move: usize,
    pub already_in_target: usize,
    pub references: usize,
    /// Links dropped because the user answered Drop. Bin objects are not here.
    pub dropped: usize,
    /// Links dropped because the object is in the Bin. The user is never asked.
    pub in_bin: usize,
    pub pending: usize,
    pub needs_fetch: usize,
}
