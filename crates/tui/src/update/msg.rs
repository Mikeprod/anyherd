use anyherd_backend::ObjectPage;
use anyherd_core::{ObjectId, ObjectSummary, ObjectType, Property, PropertyValue, Space, SpaceId};

use crossterm::event::KeyEvent;

use crate::copy_flow::ObjectNames;

use crate::schema_flow::TypeSteps;

use crate::state::Detail;

use anyherd_core::plan::Plan;

use anyherd_core::schema::SchemaStep;

use anyherd_move::SourceAction;

use anyherd_move::log::Record;

use anyherd_move::Report;

use crate::log_flow::LogEntry;

use std::path::PathBuf;

/// A read that failed: the backend's text, and the object it failed on, so the notice can
/// name it. `object` is None when the failure was for the whole space, not one object.
#[derive(Debug, Clone, PartialEq)]
pub struct ObjectFailure {
    pub object: Option<ObjectId>,
    pub text: String,
}

#[derive(Debug)]
pub enum Msg {
    Init,
    Key(KeyEvent),
    /// The runtime has switched to the profile at this index in `AppState::profiles`.
    /// The screen is rebuilt and the spaces are read again.
    ProfileSwitched(usize),
    /// A left click at a screen cell. The loop checks it for a status bar path (the
    /// move log or the backup, `render::clicked_path`) before any update sees it.
    Click {
        column: u16,
        row: u16,
    },
    SpacesLoaded(Result<Vec<Space>, String>),
    /// What the key may do in each space.
    AccessLoaded(crate::access_flow::LoadedAccess),
    TypesLoaded {
        space: SpaceId,
        result: Result<Vec<ObjectType>, String>,
    },
    /// One page of the object list. `generation` and `offset` are the ones the
    /// command asked with; a page of an earlier list is dropped.
    ObjectsLoaded {
        space: SpaceId,
        type_key: Option<String>,
        generation: u64,
        offset: usize,
        result: Result<ObjectPage, String>,
    },
    /// The archived objects of `space`, for the Bin view.
    BinLoaded {
        space: SpaceId,
        result: Result<Vec<ObjectSummary>, String>,
    },
    /// A restore from the Bin ended.
    RestoreFinished {
        space: SpaceId,
        report: crate::bin_flow::RestoreReport,
    },
    /// A permanent delete from the Bin ended.
    DeleteFinished {
        space: SpaceId,
        report: crate::bin_flow::DeleteReport,
    },
    /// The labels of objects without a name, read in `space`. Objects that could
    /// not be read have no entry.
    LabelsLoaded {
        space: SpaceId,
        labels: Vec<(ObjectId, String)>,
    },
    /// The highlight has rested on an object for the delay. Ignored unless `request` is
    /// still the latest selection (`AppState::detail_request`).
    DetailDue {
        request: u64,
    },
    DetailLoaded {
        id: ObjectId,
        result: Result<Detail, String>,
    },
    /// The server answered with a 5xx for the detail: it cannot render this object as text.
    DetailUnavailable {
        id: ObjectId,
        reason: String,
    },
    /// The properties of the space, and the defined keys of each type (in the order asked).
    ChoicesLoaded {
        space: SpaceId,
        result: Result<(Vec<Property>, Vec<Vec<String>>), String>,
    },
    CurrentValuesLoaded {
        space: SpaceId,
        key: String,
        result: Result<Vec<(ObjectId, Option<PropertyValue>)>, ObjectFailure>,
    },
    /// The write ended, after `written` of `total` objects, at `error` if one happened.
    /// The templates of a move that the target already has, identical to them: each
    /// source template id with the target's template, or the reason the check failed.
    TemplatesMatched {
        source: SpaceId,
        target: SpaceId,
        result: Result<Vec<(ObjectId, ObjectId)>, ObjectFailure>,
    },
    /// The nodes of a move's objects, read in `space`. Stale replies are ignored.
    MoveNodesLoaded {
        space: SpaceId,
        result: Result<Vec<anyherd_core::plan::Node>, ObjectFailure>,
        /// The objects of the reply that are in the Bin.
        archived: Vec<ObjectId>,
        /// Each object's targets that it names only as a body mention.
        links: Vec<(ObjectId, Vec<(ObjectId, anyherd_core::plan::Via)>)>,
        /// The asked objects the source space answered 404 for.
        missing: Vec<ObjectId>,
        /// The asked objects the source space answered 410 for: deleted for good.
        gone: Vec<ObjectId>,
    },
    PropertyWritten {
        key: String,
        total: usize,
        written: usize,
        error: Option<String>,
        /// The object the write failed on, so the notice can name it. None when no write failed.
        failed_on: Option<ObjectId>,
        warnings: Vec<String>,
    },
    /// The step 0 plans of a move, one per type, for the approval screen.
    SchemaLoaded {
        target: SpaceId,
        types: Vec<TypeSteps>,
    },
    /// The step 0 creations ended. `total` is how many were asked for.
    SchemaApplied {
        target: SpaceId,
        total: usize,
        result: Result<(), String>,
    },
    /// The objects that would duplicate one in the target, and the templates that
    /// conflict with one, or why they could not be read. The copy screen asks about
    /// them before the run.
    DuplicatesFound {
        target: SpaceId,
        result: Result<crate::copy_flow::TargetChecks, ObjectFailure>,
    },
    /// `done` of the `total` moved objects have a copy so far. Sent after each
    /// object is written, while the copy runs.
    CopyProgress {
        target: SpaceId,
        done: usize,
        total: usize,
    },
    /// The copy ended. `log` is the move log's path, or why there is none.
    CopyFinished {
        target: SpaceId,
        log: String,
        result: Result<Report, String>,
    },
    /// The move logs of the moves folder, newest first, for the log screen (`L`).
    MoveLogsLoaded(Result<Vec<LogEntry>, String>),
    /// The records of the log at `path`, read for the log screen.
    MoveLogRead {
        path: PathBuf,
        result: Result<Vec<Record>, String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cmd {
    LoadSpaces,
    /// Reads what the key may do in these spaces, and the own role in the shared ones.
    LoadAccess(Vec<SpaceId>),
    LoadTypes(SpaceId),
    /// Lists one page of the objects of `space`, or only those of `type_key` when
    /// set, starting at `offset`.
    LoadObjects {
        space: SpaceId,
        type_key: Option<String>,
        generation: u64,
        offset: usize,
    },
    /// Lists the Bin of `space`: its archived objects.
    LoadBin {
        space: SpaceId,
    },
    /// Reads the label (the start of the body) of each id in `space`.
    LoadLabels {
        space: SpaceId,
        ids: Vec<ObjectId>,
    },
    /// Waits `delay`, then reports `Msg::DetailDue` with `request`. The preview of
    /// the highlighted object loads only after the highlight has rested.
    DelayDetail {
        request: u64,
        delay: std::time::Duration,
    },
    /// `others` are the other opened spaces, with their names: a link target the
    /// preview cannot read in `space` is looked for in them.
    LoadDetail {
        space: SpaceId,
        id: ObjectId,
        others: Vec<(SpaceId, String)>,
    },
    /// Reads the space's properties and the defined keys of each type.
    LoadChoices {
        space: SpaceId,
        type_keys: Vec<String>,
    },
    /// Reads `key` on each target, for the dry run.
    ReadCurrentValues {
        space: SpaceId,
        key: String,
        targets: Vec<ObjectId>,
    },
    /// Sets `key` to `value` on each id, in order, stopping at the first failure.
    WriteProperty {
        space: SpaceId,
        key: String,
        value: PropertyValue,
        ids: Vec<ObjectId>,
    },
    /// Restores the objects from the Bin, in order.
    RestoreObjects {
        space: SpaceId,
        targets: crate::bin_flow::Targets,
    },
    /// Backs up, then permanently deletes the objects, in order.
    DeleteForGood {
        space: SpaceId,
        targets: crate::bin_flow::Targets,
    },
    /// Reads the given objects in `space` as planner nodes, with the space's
    /// reference keys. For the move setup.
    ReadMoveNodes {
        space: SpaceId,
        ids: Vec<ObjectId>,
    },
    /// For each template in `source`, asks whether `target` has an identical one
    /// (`anyherd_move::identical_template`). Reads only. For the move setup.
    MatchTemplates {
        source: SpaceId,
        target: SpaceId,
        ids: Vec<ObjectId>,
    },
    /// Plans step 0 for each type: reads only.
    LoadSchema {
        source: SpaceId,
        target: SpaceId,
        type_keys: Vec<String>,
    },
    /// Runs the approved step 0 creations in `target`, in order.
    ApplySchema {
        target: SpaceId,
        steps: Vec<SchemaStep>,
    },
    /// Reads which planned objects would duplicate an object in the target.
    FindDuplicates {
        source: SpaceId,
        target: SpaceId,
        plan: Plan,
        names: ObjectNames,
    },
    /// Copies the planned objects from `source` into the plan's target, writing
    /// the move log as it goes. `confirmed` are the duplicates the user agreed to.
    /// `action` says what happens to the originals once their copies verify.
    RunCopy {
        source: SpaceId,
        target: SpaceId,
        plan: Plan,
        roots: Vec<ObjectId>,
        confirmed: Vec<ObjectId>,
        /// The answers to the default templates that would replace the target's.
        defaults: Vec<anyherd_move::DefaultDecision>,
        action: SourceAction,
        names: ObjectNames,
    },
    /// Reads the moves folder for the log screen.
    LoadMoveLogs,
    /// Reads the log at `path` for the log screen.
    ReadMoveLog {
        path: PathBuf,
    },
}
