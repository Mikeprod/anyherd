use super::*;

use anyterm_backend::Backend;

use anyterm_core::{ObjectId, PropertyValue, SpaceId};

use tokio::sync::mpsc::{self};

use crate::state::AppState;

use crate::update::{update, Cmd, Msg};

use std::collections::VecDeque;

use anyterm_backend::HttpBackend;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use serde_json::{json, Value};

use super::perform;

use crate::bulk::highlighted_key;

use crate::state::BulkStage;

/// Runs commands and feeds each reply back into `update`, as the event loop does.
pub(super) async fn run_cmds(state: &mut AppState, backend: &HttpBackend, cmds: Vec<Cmd>) {
    let (tx, _rx) = mpsc::unbounded_channel::<Msg>();
    let mut queue: VecDeque<Cmd> = cmds.into();
    while let Some(cmd) = queue.pop_front() {
        let msg = perform(cmd, backend, &tx).await;
        queue.extend(update(state, msg));
    }
}

pub(super) async fn press(state: &mut AppState, backend: &HttpBackend, code: KeyCode) {
    let cmds = update(state, Msg::Key(KeyEvent::new(code, KeyModifiers::NONE)));
    run_cmds(state, backend, cmds).await;
}

pub(super) async fn type_text(state: &mut AppState, backend: &HttpBackend, text: &str) {
    for ch in text.chars() {
        press(state, backend, KeyCode::Char(ch)).await;
    }
}

/// Moves the picker's cursor down to `key`.
pub(super) async fn select(
    state: &mut AppState,
    backend: &HttpBackend,
    key: &str,
) -> Result<(), String> {
    for _ in 0..30 {
        if highlighted_key(state).as_deref() == Some(key) {
            return Ok(());
        }
        press(state, backend, KeyCode::Char('j')).await;
    }
    Err(format!("check failed: the picker never reached `{key}`"))
}

pub(super) fn expect(ok: bool, what: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(format!("check failed: {what}"))
    }
}

/// Reads each variable in order. Panics on the first one that is unset, naming
/// it, so a run without the environment fails instead of passing.
pub(super) fn require_env<const N: usize>(names: [&str; N]) -> [String; N] {
    names.map(|name| {
        std::env::var(name).unwrap_or_else(|_| {
            panic!("{name} is unset: load the live environment, see docs/LIVE-TESTS.md")
        })
    })
}

pub(super) fn preview_writes(state: &AppState) -> Option<usize> {
    match &state.bulk.as_ref()?.stage {
        BulkStage::Preview { plan, .. } => Some(plan.writes().len()),
        _ => None,
    }
}

pub(super) fn picker_open(state: &AppState) -> bool {
    matches!(
        state.bulk.as_ref().map(|edit| &edit.stage),
        Some(BulkStage::Choosing { .. })
    )
}

pub(super) async fn read(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
    key: &str,
) -> Result<Option<PropertyValue>, String> {
    let values = backend
        .object_properties(space, id)
        .await
        .map_err(|error| error.to_string())?;
    Ok(values.get(key).cloned())
}

pub(super) async fn create_probe(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
    name: &str,
) -> ObjectId {
    let body = json!({ "type": "task", "name": name, "template": "none" });
    let response: Value = client
        .post(format!("{url}/v2/spaces/{space}/objects"))
        .bearer_auth(key)
        .header("Anytype-Version", VERSION)
        .json(&body)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    ObjectId::new(response["id"].as_str().unwrap())
}

/// Archives, then deletes permanently, so no probe stays in the Bin.
pub(super) async fn delete_probe(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
    id: &ObjectId,
) {
    for suffix in ["", "?permanent=true"] {
        client
            .delete(format!("{url}/v2/spaces/{space}/objects/{id}{suffix}"))
            .bearer_auth(key)
            .header("Anytype-Version", VERSION)
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
    }
}

/// Points the move log at a folder that only this test uses, and holds the copy
/// lock until the returned guard is dropped. The log name is `<seconds>-<source>
/// -to-<target>`, so two copies in the same second would otherwise share it.
pub(super) async fn own_data_home(test: &str) -> tokio::sync::MutexGuard<'static, ()> {
    let guard = COPY_LOCK.lock().await;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "anyterm-live-{test}-{}-{nanos}",
        std::process::id()
    ));
    std::env::set_var("XDG_DATA_HOME", dir);
    guard
}

pub(super) fn skip_unless_set(names: &[&str]) -> bool {
    use std::io::Write as _;
    let missing: Vec<&str> = names
        .iter()
        .copied()
        .filter(|name| std::env::var(name).map_or(true, |value| value.is_empty()))
        .collect();
    if missing.is_empty() {
        return false;
    }
    let _ = writeln!(
        std::io::stderr(),
        "SKIPPED, not set: {} (docs/LIVE-TESTS.md)",
        missing.join(", ")
    );
    true
}
