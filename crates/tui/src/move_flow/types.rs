use std::collections::{BTreeMap, BTreeSet};

use anyterm_core::plan::{Decisions, Graph};

use anyterm_core::{ObjectId, Space, SpaceId};

/// The target picker. `roots` are fixed when it opens.
#[derive(Debug, Clone, PartialEq)]
pub struct MoveTarget {
    pub roots: Vec<ObjectId>,
    /// The spaces the user can move to: every space except the active one.
    pub spaces: Vec<Space>,
    pub cursor: usize,
}

/// A move being set up: the planner's graph grows as the reads come back.
#[derive(Debug, Clone, PartialEq)]
pub struct MoveLoad {
    pub source: SpaceId,
    pub target: SpaceId,
    pub roots: Vec<ObjectId>,
    pub graph: Graph,
    /// Every object already asked for, so a missing one cannot be asked for twice.
    pub asked: BTreeSet<ObjectId>,
    /// Decisions the setup makes itself: a mention the source cannot answer is a Reference.
    pub decisions: Decisions,
    /// Objects the source could not answer. They cannot be read, so the review may not move them.
    pub unreadable: BTreeSet<ObjectId>,
    /// Link targets the source could not answer, to be read from the target space.
    pub checks: BTreeSet<ObjectId>,
    /// Templates already asked about in the target, so each is asked once.
    pub templates_asked: BTreeSet<ObjectId>,
    /// Templates the target has identical, by source id: the target's template. Planned
    /// as reused, so the user is not asked about them and they have no review row.
    pub reuse: BTreeMap<ObjectId, ObjectId>,
}
