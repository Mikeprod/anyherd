//! The move executor's log (DESIGN.md section 7, "Move log"). Each action is a
//! JSON line, written and synced before the side effect it describes, so a crash
//! leaves a record of what may have happened. Recovery and the link rewrite read
//! the same file.
//!
//! Ids are plain strings here; the executor passes them in from the backend.

pub mod backup;
pub mod collection_copy;
pub mod copy_run;
pub mod exec;
pub mod file_copy;
pub mod input;
pub mod log;
pub mod query_copy;

pub use exec::{find_default_conflicts, find_template_conflicts, identical_template};
pub use exec::{
    find_duplicates, find_target_matches, run, run_and_delete, run_and_delete_decided,
    run_confirmed, run_decided, run_with_progress, Candidate, Copyable, DefaultConflict,
    DefaultDecision, Deletion, Duplicate, ExecError, Journal, Report, ReusedFile, SourceAction,
    TargetMatches, TemplateConflict, ValueDiff,
};
pub use log::{
    created_copies, id_map, log_dir, log_file_name, parse, restore_log_file_name,
    unfinished_copies, FileLog, LogError, Record, UnfinishedCopy,
};
