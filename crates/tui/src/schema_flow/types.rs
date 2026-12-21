use anyterm_core::schema::SchemaStep;

use anyterm_core::{ObjectId, SpaceId};

/// The approval screen, open from the review.
#[derive(Debug, Clone, PartialEq)]
pub struct SchemaScreen {
    pub source: SpaceId,
    pub target: SpaceId,
    pub stage: Stage,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    /// Waiting for the planned steps of every type.
    Loading,
    /// The plan is on screen. `approved` creations have had their key typed, and
    /// `typed` must equal the key of the next one.
    Ready {
        types: Vec<TypeSteps>,
        typed: String,
        approved: usize,
        error: Option<String>,
    },
    /// Creations in flight. Nothing else is accepted until they end. `held` are the
    /// objects kept out of the copy, for the copy screen.
    Applying { total: usize, held: Vec<Held> },
}

/// An object kept out of the move, because its type cannot be created here.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub id: ObjectId,
    pub name: String,
    pub type_key: String,
    pub reason: String,
}

/// The plan for one type: its steps, or why it cannot be planned.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeSteps {
    pub type_key: String,
    pub result: Result<Vec<SchemaStep>, String>,
}
