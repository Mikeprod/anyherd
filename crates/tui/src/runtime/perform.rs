use super::*;

use anyherd_backend::{apply_schema_steps, plan_type_creation, Backend, BackendError};

use tokio::sync::mpsc::UnboundedSender;

use crate::copy_flow::ObjectNames;
use crate::schema_flow::{describe_refusal, TypeSteps};

use crate::update::{Cmd, Msg, ObjectFailure};

use anyherd_core::plan::Plan;
use anyherd_core::schema::SchemaStep;
use anyherd_core::{ObjectId, SpaceId};
use anyherd_move::{DefaultDecision, SourceAction};

/// Runs one command against the backend and returns the reply. A long command
/// may send earlier messages through `tx` first (the copy's progress).
/// `pub(crate)` so the live test can drive the same code path.
pub(crate) async fn perform<B: Backend>(cmd: Cmd, backend: &B, tx: &UnboundedSender<Msg>) -> Msg {
    match cmd {
        Cmd::RestoreObjects { .. }
        | Cmd::DeleteForGood { .. }
        | Cmd::WriteProperty { .. }
        | Cmd::LoadSchema { .. }
        | Cmd::ApplySchema { .. }
        | Cmd::FindDuplicates { .. }
        | Cmd::MatchTemplates { .. }
        | Cmd::RunCopy { .. } => perform_change(cmd, backend, tx).await,
        _ => perform_read(cmd, backend).await,
    }
}

/// Runs the commands that only read. `perform` sends every other command to `perform_change`.
async fn perform_read<B: Backend>(cmd: Cmd, backend: &B) -> Msg {
    match cmd {
        Cmd::LoadSpaces => Msg::SpacesLoaded(backend.spaces().await.map_err(read_error)),
        Cmd::LoadAccess(spaces) => {
            Msg::AccessLoaded(super::access::load_access(backend, &spaces).await)
        }
        Cmd::LoadTypes(space) => load_types(backend, space).await,
        Cmd::LoadObjects {
            space,
            type_key,
            generation,
            offset,
        } => load_objects(backend, space, type_key, generation, offset).await,
        Cmd::LoadBin { space } => load_bin(backend, space).await,
        Cmd::LoadLabels { space, ids } => {
            let labels = load_labels(backend, &space, &ids).await;
            Msg::LabelsLoaded { space, labels }
        }
        Cmd::DelayDetail { request, delay } => {
            tokio::time::sleep(delay).await;
            Msg::DetailDue { request }
        }
        Cmd::LoadDetail { space, id, others } => {
            load_detail_msg(backend, &space, id, &others).await
        }
        Cmd::LoadChoices { space, type_keys } => {
            let result = load_choices(backend, &space, &type_keys).await;
            Msg::ChoicesLoaded { space, result }
        }
        Cmd::ReadCurrentValues {
            space,
            key,
            targets,
        } => {
            let result = read_values(backend, &space, &key, &targets).await;
            Msg::CurrentValuesLoaded { space, key, result }
        }
        Cmd::ReadMoveNodes { space, ids } => read_nodes_msg(backend, space, ids).await,
        Cmd::LoadMoveLogs => Msg::MoveLogsLoaded(read_move_logs()),
        Cmd::ReadMoveLog { path } => {
            let result = read_move_log(&path);
            Msg::MoveLogRead { path, result }
        }
        _ => unreachable!("perform sends only read commands to perform_read"),
    }
}

/// Runs the commands that write to Anytype or plan a write. `perform` sends only these here.
async fn perform_change<B: Backend>(cmd: Cmd, backend: &B, tx: &UnboundedSender<Msg>) -> Msg {
    match cmd {
        Cmd::RestoreObjects { space, targets } => {
            let report = crate::bin_flow::restore(backend, &space, &targets).await;
            Msg::RestoreFinished { space, report }
        }
        Cmd::DeleteForGood { space, targets } => {
            let report = crate::bin_flow::delete_for_good(backend, &space, &targets).await;
            Msg::DeleteFinished { space, report }
        }
        Cmd::WriteProperty {
            space,
            key,
            value,
            ids,
        } => write_values(backend, &space, key, &value, &ids).await,
        Cmd::LoadSchema {
            source,
            target,
            type_keys,
        } => load_schema(backend, &source, &target, &type_keys).await,
        Cmd::ApplySchema { target, steps } => apply_schema_msg(backend, target, steps).await,
        Cmd::FindDuplicates {
            source,
            target,
            plan,
            names,
        } => find_duplicates_msg(backend, &source, target, &plan, &names).await,
        Cmd::MatchTemplates {
            source,
            target,
            ids,
        } => match_templates_msg(backend, source, target, &ids).await,
        Cmd::RunCopy {
            source,
            target,
            plan,
            roots,
            confirmed,
            defaults,
            action,
            names,
        } => {
            let copy = CopyCall {
                source: &source,
                target,
                plan: &plan,
                roots: &roots,
                confirmed: &confirmed,
                defaults: &defaults,
                action,
                names: &names,
            };
            run_copy_msg(backend, tx, copy).await
        }
        _ => unreachable!("perform sends only change commands to perform_change"),
    }
}

async fn load_types<B: Backend>(backend: &B, space: SpaceId) -> Msg {
    let result = backend.types(&space).await.map_err(read_error);
    Msg::TypesLoaded { space, result }
}

async fn load_objects<B: Backend>(
    backend: &B,
    space: SpaceId,
    type_key: Option<String>,
    generation: u64,
    offset: usize,
) -> Msg {
    let result = backend
        .objects_page(&space, type_key.as_deref(), offset)
        .await
        .map_err(read_error);
    Msg::ObjectsLoaded {
        space,
        type_key,
        generation,
        offset,
        result,
    }
}

async fn load_bin<B: Backend>(backend: &B, space: SpaceId) -> Msg {
    let result = backend.archived_objects(&space).await.map_err(read_error);
    Msg::BinLoaded { space, result }
}

/// A 5xx for one object means the server cannot render it as text, so that one
/// preview says so instead of showing an error.
async fn load_detail_msg<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: ObjectId,
    others: &[(SpaceId, String)],
) -> Msg {
    match load_detail(backend, space, &id, others).await {
        Ok(detail) => Msg::DetailLoaded {
            id,
            result: Ok(detail),
        },
        Err(error) if error.is_server_error() => Msg::DetailUnavailable {
            id,
            reason: error.to_string(),
        },
        Err(error) => Msg::DetailLoaded {
            id,
            result: Err(read_error(error)),
        },
    }
}

/// Reads the move-setup nodes. On failure the other lists come back empty.
async fn read_nodes_msg<B: Backend>(backend: &B, space: SpaceId, ids: Vec<ObjectId>) -> Msg {
    let (result, archived, links, missing, gone) = match read_move_nodes(backend, &space, &ids)
        .await
    {
        Ok((nodes, archived, links, missing, gone)) => (Ok(nodes), archived, links, missing, gone),
        Err(error) => (Err(error), Vec::new(), Vec::new(), Vec::new(), Vec::new()),
    };
    Msg::MoveNodesLoaded {
        space,
        result,
        archived,
        links,
        missing,
        gone,
    }
}

/// Plans step 0 for each type. A type that cannot be planned keeps its error text
/// and the others still get planned.
async fn load_schema<B: Backend>(
    backend: &B,
    source: &SpaceId,
    target: &SpaceId,
    type_keys: &[String],
) -> Msg {
    let mut types = Vec::with_capacity(type_keys.len());
    for type_key in type_keys {
        let result = match plan_type_creation(backend, source, target, type_key).await {
            Ok(Ok(steps)) => Ok(steps),
            Ok(Err(refusal)) => Err(describe_refusal(&refusal)),
            Err(error) => Err(error.to_string()),
        };
        types.push(TypeSteps {
            type_key: type_key.clone(),
            result,
        });
    }
    Msg::SchemaLoaded {
        target: target.clone(),
        types,
    }
}

/// The arguments of one copy run, as `Cmd::RunCopy` carries them.
struct CopyCall<'a> {
    source: &'a SpaceId,
    target: SpaceId,
    plan: &'a Plan,
    roots: &'a [ObjectId],
    confirmed: &'a [ObjectId],
    defaults: &'a [DefaultDecision],
    action: SourceAction,
    names: &'a ObjectNames,
}

/// Runs the approved step 0 creations in `target`, in order.
async fn apply_schema_msg<B: Backend>(backend: &B, target: SpaceId, steps: Vec<SchemaStep>) -> Msg {
    let total = steps.len();
    let result = apply_schema_steps(backend, &target, &steps)
        .await
        .map_err(|error| error.to_string());
    Msg::SchemaApplied {
        target,
        total,
        result,
    }
}

async fn find_duplicates_msg<B: Backend>(
    backend: &B,
    source: &SpaceId,
    target: SpaceId,
    plan: &Plan,
    names: &ObjectNames,
) -> Msg {
    let result = checks_of(backend, source, plan, names).await;
    Msg::DuplicatesFound { target, result }
}

/// Copies the planned objects, sending each progress step to the loop as it goes.
async fn run_copy_msg<B: Backend>(
    backend: &B,
    tx: &UnboundedSender<Msg>,
    call: CopyCall<'_>,
) -> Msg {
    let target = call.target;
    let mut progress = |done: usize, total: usize| {
        // The receiver is gone only when the app is shutting down.
        let _ = tx.send(Msg::CopyProgress {
            target: target.clone(),
            done,
            total,
        });
    };
    let (log, result) = copy_objects_decided(
        backend,
        call.source,
        call.plan,
        call.roots,
        call.confirmed,
        call.defaults,
        call.names,
        unix_seconds(),
        call.action,
        &mut progress,
    )
    .await;
    Msg::CopyFinished {
        target,
        log,
        result,
    }
}

const UNREACHABLE_TEXT: &str =
    "Cannot reach Anytype. Open the Anytype desktop app, then press [r] to reload.";

/// The text shown when a read fails. A refused or timed-out connection means
/// Anytype is not running, so it is named in plain words; other errors keep their text.
fn read_error(error: BackendError) -> String {
    if error.is_unreachable() {
        UNREACHABLE_TEXT.to_string()
    } else {
        error.to_string()
    }
}

/// Reads which source templates the target already has, and sends them back with the spaces.
async fn match_templates_msg<B: Backend>(
    backend: &B,
    source: SpaceId,
    target: SpaceId,
    ids: &[ObjectId],
) -> Msg {
    let result = match_templates(backend, &source, &target, ids).await;
    Msg::TemplatesMatched {
        source,
        target,
        result,
    }
}

/// The source templates that the target already has identical, by id. Stops at the
/// first read that fails. Reads only.
async fn match_templates<B: Backend>(
    backend: &B,
    source: &SpaceId,
    target: &SpaceId,
    ids: &[ObjectId],
) -> Result<Vec<(ObjectId, ObjectId)>, ObjectFailure> {
    let mut identical = Vec::new();
    for id in ids {
        let twin = anyherd_move::identical_template(backend, source, target, id)
            .await
            .map_err(|error| ObjectFailure {
                object: Some(id.clone()),
                text: error.to_string(),
            })?;
        if let Some(twin) = twin {
            identical.push((id.clone(), twin));
        }
    }
    Ok(identical)
}

#[cfg(test)]
mod tests {
    use super::*;

    use anyherd_backend::{ApiKey, HttpBackend};

    #[tokio::test]
    async fn a_refused_connection_reads_as_anytype_not_running() {
        // Nothing listens on port 1, so the connection is refused at once.
        let key = ApiKey::new("test-key").unwrap();
        let backend = HttpBackend::new("http://127.0.0.1:1", "2025-11-08", &key).unwrap();
        let error = backend.spaces().await.unwrap_err();
        assert_eq!(read_error(error), UNREACHABLE_TEXT);
    }

    #[test]
    fn other_errors_keep_their_text() {
        let error = BackendError::Config("bad url".into());
        assert_eq!(read_error(error), "backend configuration: bad url");
    }
}
