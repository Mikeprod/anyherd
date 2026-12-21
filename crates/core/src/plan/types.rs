use std::collections::BTreeMap;

use thiserror::Error;

use crate::{ObjectId, SpaceId};

/// What happens to a dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Copy into the target space and delete the source later.
    Move,
    /// Keep the link to the object where it is.
    Reference,
    /// Remove the link from the moved object.
    Drop,
}

/// What `plan` does with a dependency the user has not decided on.
/// Mirrors `move.default_on_missing_dependency` in DESIGN.md section 9.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MissingPolicy {
    /// Leave it pending, with a suggestion, for the user to decide.
    #[default]
    Ask,
    Move,
    Reference,
    Drop,
}

/// One object as the planner sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: ObjectId,
    pub space: SpaceId,
    /// The object's name, shown to the user. Empty when the API gave none.
    pub name: String,
    pub type_key: String,
    /// Outgoing references: `ObjectDetail::outgoing()` in the design.
    pub refs: Vec<ObjectId>,
}

/// How one object links to another. An object can link to the same target in
/// several ways at once, for example a property and a mention.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Via {
    /// An `objects`-format property, by its key.
    Property(String),
    /// A mention in the body.
    Mention,
    /// A `link` block in the body.
    BodyLink,
    /// A file, image, video, audio or PDF block in the body. The block points at a file
    /// object, which the copy must move with it: a block cannot point across spaces.
    FileBlock,
    /// An item of a collection.
    Member,
}

impl std::fmt::Display for Via {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Via::Property(key) => write!(f, "property {key}"),
            Via::Mention => write!(f, "mention"),
            Via::BodyLink => write!(f, "body link"),
            Via::FileBlock => write!(f, "file block"),
            Via::Member => write!(f, "collection member"),
        }
    }
}

/// The user's selection and target space.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub roots: Vec<ObjectId>,
    pub target: SpaceId,
}

/// Explicit per-object answers. Entries for roots are ignored: roots always move.
pub type Decisions = BTreeMap<ObjectId, Decision>;

/// A dependency that needs a decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    pub id: ObjectId,
    pub space: SpaceId,
    pub name: String,
    pub type_key: String,
    /// First object found linking to this one.
    pub referenced_by: ObjectId,
    /// True when the dependency lives in the source space.
    pub in_source: bool,
    /// Move for an object: a link from a moved copy cannot point at another space, so
    /// the user is offered to move the dependency along (`docs/DESIGN.md` section 7).
    /// None for a template: the user decides it, with no default (`docs/OPEN-QUESTIONS.md`, question 12).
    pub suggested: Option<Decision>,
    /// The ways the moved objects link to this dependency, sorted. Shown in the review.
    pub via: Vec<Via>,
    /// True when every moved object that names this dependency does so only as a
    /// mention. Only then may the user keep a Reference: a property or body link
    /// from a copy cannot keep pointing at the source (DESIGN.md section 7, step 2).
    pub reference_allowed: bool,
}

/// The result of one planning pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub source: SpaceId,
    pub target: SpaceId,
    /// Roots and every dependency decided Move, in discovery order. A template in
    /// `reused` is here too: the copy reuses the target's template, so it still runs
    /// through the move, but it is not a copy and is left out of the counts.
    pub to_move: Vec<ObjectId>,
    /// Dependency templates the target already has, identical: source template to the
    /// target's template. Each is also in `to_move`. Its copy reuses the target's one.
    pub reused: BTreeMap<ObjectId, ObjectId>,
    /// Dependencies that already live in the target space.
    pub already_in_target: Vec<ObjectId>,
    /// Dependencies decided Reference.
    pub references: Vec<ObjectId>,
    /// Dependencies decided Drop.
    pub dropped: Vec<ObjectId>,
    /// Dependencies in the Bin. They are also in `dropped`, and are never asked about.
    pub in_bin: Vec<ObjectId>,
    /// Dependencies with no decision yet (empty when the policy is not `Ask`).
    pub pending: Vec<Pending>,
    /// Referenced objects the graph does not hold. Fetch them and plan again.
    pub needs_fetch: Vec<ObjectId>,
}

impl Plan {
    /// The objects the move copies: `to_move` without the templates the target reuses.
    #[must_use]
    pub fn copy_count(&self) -> usize {
        self.to_move.len() - self.reused.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PlanError {
    #[error("no objects selected")]
    NoRoots,
    #[error("object {0} is not in the graph")]
    UnknownRoot(ObjectId),
    #[error("the selection spans more than one space")]
    MixedSpaces,
    #[error("the source and the target are the same space")]
    SameSpace,
}
