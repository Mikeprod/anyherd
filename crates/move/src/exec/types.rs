use std::collections::BTreeMap;
use std::path::PathBuf;

use anyterm_backend::BackendError;

use anyterm_core::mention::Mention;

use anyterm_core::{ObjectId, PropertyValue};

use thiserror::Error;

use crate::log::LogError;

/// One source object as the executor copies it, read from the source space.
#[derive(Debug, Clone, PartialEq)]
pub struct Copyable {
    pub id: ObjectId,
    pub type_key: String,
    pub name: String,
    pub markdown: String,
    /// The body's blocks in order, as the API reads them (`backend::Backend::object_blocks`).
    /// A copy writes these, not `markdown`. A link block is replaced by a placeholder, and
    /// a mention's markup is relinked (`copy_blocks`).
    pub blocks: Vec<serde_json::Value>,
    /// Scalar properties (text, number, checkbox), written with the create.
    pub scalars: BTreeMap<String, PropertyValue>,
    /// `objects`-format properties and their ids. Written after every copy exists.
    pub references: BTreeMap<String, Vec<ObjectId>>,
    /// Ids of `link` blocks in the body. A copy with any is refused: body links
    /// cannot be rewritten yet.
    pub body_links: Vec<ObjectId>,
    /// Mentions in the body. `markdown` holds their text as plain text; each copy
    /// gets the markup back, pointing at the target's copy, the same object, or
    /// nothing (`copy_markdown`).
    pub mentions: Vec<Mention>,
    /// The items of a collection, in its stored order. Empty for other types.
    /// They are dependencies of the collection: the planner moves them with it.
    pub members: Vec<ObjectId>,
    /// For a template: the type it is for, its blocks, and whether it is its type's
    /// default. None for every other object.
    pub template: Option<TemplateData>,
    /// The emoji of the object's icon, when it has an emoji icon. A copy gets the same
    /// icon (`copy::create_new`). Other kinds of icon are not copied yet.
    pub icon: Option<String>,
}

/// A template as the executor copies it (`docs/OPEN-QUESTIONS.md`, question 12).
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateData {
    pub template_for: String,
    /// The blocks of the template's document, with their full ids.
    pub blocks: serde_json::Value,
    /// True when the template is the default of its type in the source.
    pub is_default: bool,
}

/// A moved default template whose type already has another default in the target.
/// The copy screen asks the user, who replaces that default or keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultConflict {
    /// The moved template.
    pub source: ObjectId,
    pub name: String,
    pub type_key: String,
    /// The target's default for the type, and its name.
    pub current: ObjectId,
    pub current_name: String,
}

/// The user's answer to a `DefaultConflict`. `current` is the default the user saw:
/// an answer does not apply if the target's default has changed since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefaultDecision {
    pub source: ObjectId,
    pub current: ObjectId,
    /// True: the copy becomes the default. False: the target keeps its default.
    pub replace: bool,
}

/// What a run did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// The backup of the originals, taken before any write (DESIGN.md section 8).
    /// Set by the caller that wrote it, not by the executor.
    pub backup: Option<PathBuf>,
    pub copied: usize,
    /// Objects already in the target, used instead of a new copy.
    pub reused: usize,
    /// Copies an earlier crashed run made and did not log, found in the target and
    /// adopted by this run (DESIGN.md section 7, "Move log").
    pub adopted: usize,
    /// The copy of each moved original, old to new. Set by the run, and read by
    /// the delete step.
    pub copies: BTreeMap<ObjectId, ObjectId>,
    /// Originals archived into the source Bin by the delete step (`run_and_delete`).
    pub deleted: Vec<ObjectId>,
    /// Originals kept by the delete step, with an object outside the move that
    /// still links to each.
    pub kept: Vec<(ObjectId, ObjectId)>,
    pub links_rewritten: usize,
    pub links_dropped: usize,
}

/// A moved object whose copy would be a second object: the target already has
/// objects with its name and type, and none equals the copy. The user confirms
/// each one before the run creates it (DESIGN.md section 7, step 4).
#[derive(Debug, Clone, PartialEq)]
pub struct Duplicate {
    pub source: ObjectId,
    pub name: String,
    pub type_key: String,
    /// The moved object's body, and the values the move sets.
    pub body: String,
    pub values: BTreeMap<String, PropertyValue>,
    /// The target's objects with that name and type, in the target's order.
    pub existing: Vec<Candidate>,
}

/// A moved file the target already holds, with the same name and the same bytes. It is
/// not uploaded and not asked about: its copy is the target's file (ADR-0037).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReusedFile {
    pub source: ObjectId,
    pub name: String,
    /// The target's file the copy resolves to.
    pub existing: ObjectId,
}

/// What the target already holds of the moved objects: the duplicates to ask about, and
/// the files that are reused.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TargetMatches {
    pub duplicates: Vec<Duplicate>,
    pub reused_files: Vec<ReusedFile>,
}

/// An object in the target that a duplicate would sit beside, for the comparison:
/// its body, and the values the move sets.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    pub id: ObjectId,
    pub body: String,
    pub values: BTreeMap<String, PropertyValue>,
}

#[derive(Debug, Error)]
pub enum ExecError {
    #[error("the plan still has {0} undecided dependencies")]
    Undecided(usize),
    #[error("these objects already exist in the target by name, and their copies are not confirmed: {0}")]
    UnconfirmedDuplicates(String),
    #[error("the plan could not read {} objects, so it cannot run. Nothing was written. Their ids: {}", .0.len(), join_ids(.0))]
    NeedsFetch(Vec<ObjectId>),
    #[error("copies were started but not recorded, and the log has no time for them to match: {0:?}. Check the target for their copies before running the move again")]
    Unfinished(Vec<String>),
    #[error("the copy of {old} was started and not recorded, and {candidates:?} may be it. Delete the ones that are not the copy, then run the move again")]
    AmbiguousRecovery {
        old: String,
        candidates: Vec<String>,
    },
    #[error("no source data was given for {0}")]
    MissingSource(ObjectId),
    #[error("{0} has no copy yet")]
    NoCopy(ObjectId),
    #[error("{id} is a {kind} object, which this move does not copy yet")]
    Unbuilt { id: ObjectId, kind: &'static str },
    #[error("{outer:?} holds the collection {inner:?}, which this move cannot copy. Nothing was written: move {inner:?} out of {outer:?} first")]
    NestedCollection { outer: String, inner: String },
    #[error("the target already has a template named {name:?} for {type_key} with other content. Nothing was written: drop that template in the review, or change the one in the target")]
    TemplateDiffers { name: String, type_key: String },
    #[error("the target type {type_key} has the default template {current:?}, and {name:?} would become the default in its place. Nothing was written: answer that on the copy screen, either replace the default or keep it")]
    DefaultUndecided {
        type_key: String,
        current: String,
        name: String,
    },
    #[error("{copy} links to {target}, which stays in the source through a property. Choose Move or Drop for {target}: a property link cannot keep a reference")]
    KeptLink { copy: ObjectId, target: ObjectId },
    #[error("{copy} links to {target}, which the plan does not place")]
    Unplanned { copy: ObjectId, target: ObjectId },
    #[error("the mention of {text:?} in {object} is not in its markdown, so it cannot be placed")]
    MentionNotFound { object: ObjectId, text: String },
    #[error("{0} mentions itself or a cycle of moved objects, and a copy cannot name a copy not yet made")]
    MentionCycle(ObjectId),
    #[error("verify failed: {0}")]
    Verify(String),
    #[error(transparent)]
    Log(#[from] LogError),
    #[error(transparent)]
    Backend(#[from] BackendError),
    #[error(transparent)]
    Planner(#[from] anyterm_core::plan::PlanError),
    /// A read failed for one object while the move checked or copied it. The error keeps
    /// the object, so a notice can name it.
    #[error("{object}: {error}")]
    OnObject {
        object: ObjectId,
        error: Box<ExecError>,
    },
}

impl ExecError {
    /// Says which object this error is for. An error that already names an object keeps it.
    #[must_use]
    pub fn for_object(self, object: &ObjectId) -> Self {
        match self {
            ExecError::OnObject { .. } => self,
            error => ExecError::OnObject {
                object: object.clone(),
                error: Box::new(error),
            },
        }
    }
}

/// The ids as one comma-separated list, for an error message.
fn join_ids(ids: &[ObjectId]) -> String {
    ids.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Where a reference of a moved object ends up in the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Placement {
    /// The target object is a copy made by this move.
    Moved,
    /// The target object is already in the target space.
    Kept,
    /// The link is removed.
    Dropped,
    /// The target stays in the source and the link keeps pointing at it. Only a body
    /// link or a mention can do that: a body link is written as a markdown link.
    Referenced,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> ObjectId {
        ObjectId::new(value)
    }

    #[test]
    fn for_object_names_an_error_that_does_not_name_one() {
        let error = ExecError::Undecided(2).for_object(&id("a"));
        assert!(matches!(
            &error,
            ExecError::OnObject { object, .. } if object == &id("a")
        ));
        assert_eq!(
            error.to_string(),
            "a: the plan still has 2 undecided dependencies"
        );
    }

    #[test]
    fn for_object_keeps_the_object_an_error_already_names() {
        let error = ExecError::Undecided(1)
            .for_object(&id("a"))
            .for_object(&id("b"));
        assert!(matches!(
            &error,
            ExecError::OnObject { object, .. } if object == &id("a")
        ));
    }
}
