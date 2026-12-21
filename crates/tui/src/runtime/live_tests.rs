use super::{copy_objects, load_detail, perform, unix_seconds};
mod bin_actions_live;
mod copy_live;
mod edit_live;
mod helpers;
mod log_live;
mod permanent_live;
mod preview_live;
mod scenario;
mod schema_helpers;

use helpers::*;
use scenario::*;
use schema_helpers::*;

const VERSION: &str = "2025-11-08";
const PROBE_FILTER: &str = r#"name:"tui m3 probe""#;

/// The copy tests set `XDG_DATA_HOME`, which is shared by the whole process, so
/// they take this lock and hold it for the whole test.
static COPY_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
