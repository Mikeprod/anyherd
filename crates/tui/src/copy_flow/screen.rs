use anyterm_core::plan::Plan;

use anyterm_core::{ObjectId, SpaceId};

use anyterm_move::{
    DefaultConflict, DefaultDecision, Duplicate, ReusedFile, SourceAction, TemplateConflict,
};

use crate::schema_flow::Held;

/// The names of the objects a copy run may mention, by id (defined in `anyterm_move`).
pub use anyterm_move::copy_run::ObjectNames;

/// One reference from a moved object to an object in the Bin, by name.
#[derive(Debug, Clone, PartialEq)]
pub struct BinReference {
    pub from: String,
    pub to: String,
    pub via: anyterm_core::plan::Via,
}

/// The copy screen, opened by `open`. It is modal.
#[derive(Debug, Clone, PartialEq)]
pub struct CopyScreen {
    pub source: SpaceId,
    pub target: SpaceId,
    /// The spaces' names, for the screen. The IDs are kept for the run.
    pub source_name: String,
    pub target_name: String,
    /// The plan as the user decided it in the review.
    pub plan: Plan,
    /// What the run does with the originals. Chosen on the screen with `m` or `k`;
    /// `None` until the user chooses, and Enter does nothing until then.
    pub action: Option<CopyAction>,
    pub roots: Vec<ObjectId>,
    /// Objects kept out of this copy, shown on the screen.
    pub held: Vec<Held>,
    /// The names of the Bin objects the plan drops. They are not copied, and a
    /// link to one of them is dropped, so the user sees them before the move.
    pub bin_names: Vec<String>,
    /// The references from copies to Bin objects, shown before the run.
    pub bin_references: Vec<BinReference>,
    /// Moved files the target already holds with the same name and bytes. They are not
    /// uploaded and not asked about (ADR-0037).
    pub reused_files: Vec<ReusedFile>,
    /// Moved templates whose name and type match a target template with other
    /// content. Each one is answered on the screen: `m` copies it as new, `d` holds
    /// it out.
    pub templates: Vec<TemplateConflict>,
    /// The templates answered with `m`, to be copied as new.
    pub as_new: Vec<ObjectId>,
    /// Moved default templates that would replace the target's default. Each one is
    /// answered on the screen: `y` replaces it, `n` keeps the target's default.
    pub defaults: Vec<DefaultConflict>,
    /// The answers given so far, to be passed to the run.
    pub default_answers: Vec<DefaultDecision>,
    /// Moved objects with a copy so far, updated while the run is in flight.
    pub done: usize,
    /// The names the run's messages use.
    pub names: ObjectNames,
    pub stage: CopyStage,
}

/// What the target holds that the moved objects clash with: duplicates, and
/// templates with other content. Read before the copy screen asks anything.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TargetChecks {
    pub duplicates: Vec<Duplicate>,
    pub reused_files: Vec<ReusedFile>,
    pub templates: Vec<TemplateConflict>,
    pub defaults: Vec<DefaultConflict>,
}

impl TargetChecks {
    /// The checks of a target with these duplicates and no template conflicts.
    pub fn duplicates(duplicates: Vec<Duplicate>) -> Self {
        Self {
            duplicates,
            reused_files: Vec::new(),
            templates: Vec::new(),
            defaults: Vec::new(),
        }
    }
}

/// What a run does with the originals. A move archives each original into the
/// source Bin once its copy verifies (DESIGN.md section 7, step 9). A move for
/// good deletes them permanently instead, which is the dangerous choice. A copy
/// leaves them where they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyAction {
    Move,
    MoveForGood,
    Copy,
}

impl CopyAction {
    /// What the executor does with the originals for this action.
    pub fn source_action(self) -> SourceAction {
        match self {
            CopyAction::Move => SourceAction::Bin,
            CopyAction::MoveForGood => SourceAction::Permanent,
            CopyAction::Copy => SourceAction::Keep,
        }
    }

    /// The words the confirm prompt uses for this action.
    pub fn verb(self) -> &'static str {
        match self {
            CopyAction::Move => "move",
            CopyAction::MoveForGood => "move for good",
            CopyAction::Copy => "copy",
        }
    }
}

/// The progress line of the copy screen, for `done` of `total` objects.
pub fn progress_text(done: usize, total: usize) -> String {
    format!("Copied {done} of {total} objects")
}

#[derive(Debug, Clone, PartialEq)]
pub enum CopyStage {
    /// Reading the target for duplicates. Only Esc works.
    Checking,
    /// Waiting for the answers to the duplicates and the typed count. `typed`
    /// must equal the number of objects to copy.
    Ready {
        typed: String,
        error: Option<String>,
        /// Moved objects that would be a second copy of an object in the target.
        duplicates: Vec<Duplicate>,
        /// True once the user chose `c`: the duplicates are copied anyway.
        confirmed: bool,
        /// True while the comparison with the existing objects is shown (`v`).
        compare: bool,
    },
    /// The run is in flight. Only its result ends it.
    Running,
}
