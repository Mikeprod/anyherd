//! Live checks of the Bin actions `R` (restore) and `D` (permanent delete) against
//! a running Anytype instance. They write, but only inside the space named by
//! `ANYHERD_TEST_SPACE` (CLAUDE.md rule 1). They call the functions the screen
//! calls (`bin_flow::restore`, `bin_flow::delete_for_good`), not a copy of their loop.
//!
//! Run only when asked (docs/LIVE-TESTS.md):
//!     cargo test --workspace -- --ignored --test-threads=1 bin_actions_live
//!
//! Needs `ANYHERD_TEST_SPACE` and `ANYHERD_API_KEY`. Without them the test is skipped if it is unset. Each test creates one probe of type `task`, archives it
//! itself, and acts only on that probe's id. Cleanup runs even when an assertion
//! fails, and the result is checked, so no probe stays in the Bin.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyherd_backend::{ApiKey, Backend, HttpBackend};
use anyherd_core::{ObjectId, SpaceId};
use anyherd_move::backup;
use reqwest::{Method, StatusCode};
use serde_json::{json, Value};

use super::helpers::require_env;
use super::COPY_LOCK;
use crate::bin_flow::{delete_for_good, restore, DeleteReport, RestoreReport, Targets};
use crate::runtime::copy_run::unix_seconds;

const VERSION: &str = "2025-11-08";
const PROBE_PREFIX: &str = "anyherd bin-action probe";

/// A probe this run created. The only way to act on an object in these tests is
/// through a `Probe`, and a `Probe` is only made by `Live::create_probe`, so every
/// action reaches an id this run made. Fixtures are never reachable from here.
struct Probe {
    id: ObjectId,
    name: String,
}

impl Probe {
    fn targets(&self) -> Targets {
        vec![(self.id.clone(), self.name.clone())]
    }
}

/// The API client, the key and the one space the tests may use. No `Debug`
/// derive, so the key cannot end up in a debug print.
struct Live {
    client: reqwest::Client,
    url: String,
    key: String,
    space: SpaceId,
    backend: HttpBackend,
}

impl Live {
    fn connect(url: String, space: String, key: String) -> Result<Self, String> {
        let api_key = ApiKey::new(&key).map_err(text)?;
        let backend = HttpBackend::new(&url, VERSION, &api_key).map_err(text)?;
        Ok(Self {
            client: reqwest::Client::new(),
            url,
            key,
            space: SpaceId::new(space),
            backend,
        })
    }

    async fn call(&self, method: Method, path: &str) -> Result<reqwest::Response, String> {
        self.client
            .request(
                method,
                format!("{}/v2/spaces/{}{path}", self.url, self.space),
            )
            .bearer_auth(&self.key)
            .header("Anytype-Version", VERSION)
            .send()
            .await
            .map_err(text)
    }

    /// Creates a probe of type `task` and returns it as a `Probe`.
    async fn create_probe(&self) -> Result<Probe, String> {
        let name = format!("{PROBE_PREFIX} {}", unix_seconds());
        let body = json!({ "type": "task", "name": name, "template": "none" });
        let reply: Value = self
            .client
            .post(format!("{}/v2/spaces/{}/objects", self.url, self.space))
            .bearer_auth(&self.key)
            .header("Anytype-Version", VERSION)
            .json(&body)
            .send()
            .await
            .map_err(text)?
            .error_for_status()
            .map_err(text)?
            .json()
            .await
            .map_err(text)?;
        let id = reply["id"]
            .as_str()
            .map(ObjectId::new)
            .ok_or_else(|| "the create reply has no id".to_owned())?;
        Ok(Probe { id, name })
    }

    /// `DELETE .../objects/{id}` without `permanent`: moves the object to the Bin.
    async fn archive(&self, probe: &Probe) -> Result<(), String> {
        let path = format!("/objects/{}", probe.id);
        self.call(Method::DELETE, &path)
            .await?
            .error_for_status()
            .map(|_| ())
            .map_err(text)
    }

    async fn status(&self, probe: &Probe) -> Result<StatusCode, String> {
        let path = format!("/objects/{}", probe.id);
        Ok(self.call(Method::GET, &path).await?.status())
    }

    /// Whether the probe is in the space's Bin, read through the backend's Bin listing.
    async fn in_bin(&self, probe: &Probe) -> Result<bool, String> {
        let archived = self
            .backend
            .archived_objects(&self.space)
            .await
            .map_err(text)?;
        Ok(archived.iter().any(|object| object.id == probe.id))
    }

    /// Leaves the probe permanently deleted. A probe that is already gone (410) is
    /// left alone. A probe that is not in the Bin (for example, restored) is archived
    /// first. Then the delete goes through `delete_for_good`, so the backup runs.
    async fn purge(&self, probe: &Probe) -> Result<(), String> {
        if self.status(probe).await? == StatusCode::GONE {
            return Ok(());
        }
        if !self.in_bin(probe).await? {
            self.archive(probe).await?;
        }
        let report = delete_for_good(&self.backend, &self.space, &probe.targets()).await;
        if report.done.contains(&probe.id) {
            Ok(())
        } else {
            Err(format!("cleanup did not delete the probe: {report:?}"))
        }
    }
}

/// A fresh `XDG_DATA_HOME` for one test, held under the copy lock. Dropping it
/// restores the variable and removes the folder, also when the test fails, so the
/// backups of these tests never reach the user's real data folder.
struct DataHome {
    _lock: tokio::sync::MutexGuard<'static, ()>,
    dir: PathBuf,
    previous: Option<OsString>,
}

impl DataHome {
    async fn new(test: &str) -> Self {
        let lock = COPY_LOCK.lock().await;
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let dir = std::env::temp_dir().join(format!(
            "anyherd-live-bin-{test}-{}-{nanos}",
            std::process::id()
        ));
        let previous = std::env::var_os("XDG_DATA_HOME");
        std::env::set_var("XDG_DATA_HOME", &dir);
        Self {
            _lock: lock,
            dir,
            previous,
        }
    }

    fn backups(&self) -> PathBuf {
        backup::backup_dir(&self.dir)
    }
}

impl Drop for DataHome {
    fn drop(&mut self) {
        match self.previous.take() {
            Some(value) => std::env::set_var("XDG_DATA_HOME", value),
            None => std::env::remove_var("XDG_DATA_HOME"),
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn text<E: std::fmt::Display>(error: E) -> String {
    error.to_string()
}

fn check(ok: bool, what: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(format!("check failed: {what}"))
    }
}

fn api_url() -> String {
    std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into())
}

/// Connects with the variables the test needs. Panics, naming the variable, when
/// one is unset (`require_env`), so a run without the environment fails.
fn connect() -> Live {
    let [space, key] = require_env(["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]);
    Live::connect(api_url(), space, key)
        .unwrap_or_else(|error| panic!("the live client could not start: {error}"))
}

/// Archives the probe, restores it with `bin_flow::restore`, then checks the report
/// and the Bin.
async fn restore_round_trip(live: &Live, probe: &Probe) -> Result<(), String> {
    live.archive(probe).await?;
    check(
        live.in_bin(probe).await?,
        "the probe is in the Bin after archive",
    )?;
    let report: RestoreReport = restore(&live.backend, &live.space, &probe.targets()).await;
    check(
        report.done.contains(&probe.id),
        &format!("restore did not report the probe as done: {report:?}"),
    )?;
    check(
        report.stopped.is_none(),
        &format!("restore stopped: {report:?}"),
    )?;
    check(
        !live.in_bin(probe).await?,
        "the probe is still in the Bin after restore",
    )
}

/// Archives the probe, permanently deletes it with `bin_flow::delete_for_good`,
/// then checks the report, the backup file and the 410 on GET.
async fn delete_round_trip(live: &Live, probe: &Probe, data: &DataHome) -> Result<(), String> {
    live.archive(probe).await?;
    check(
        live.in_bin(probe).await?,
        "the probe is in the Bin after archive",
    )?;
    let report: DeleteReport = delete_for_good(&live.backend, &live.space, &probe.targets()).await;
    check(
        report.done.contains(&probe.id),
        &format!("delete did not report the probe as done: {report:?}"),
    )?;
    check(
        report.stopped.is_none() && report.created_in_app.is_empty(),
        &format!("delete stopped or skipped the probe: {report:?}"),
    )?;
    check_backup(data, &live.space, &probe.id)?;
    let status = live.status(probe).await?;
    check(
        status == StatusCode::GONE,
        &format!("GET after delete returned {status}, expected 410"),
    )
}

/// Reads back the one backup the delete wrote, with the backup module's own check.
/// The folder is fresh for this test, so exactly one file is expected.
fn check_backup(data: &DataHome, space: &SpaceId, id: &ObjectId) -> Result<(), String> {
    let files: Vec<PathBuf> = std::fs::read_dir(data.backups())
        .map_err(text)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    check(
        files.len() == 1,
        &format!("expected one backup file, found {}", files.len()),
    )?;
    let path: &Path = &files[0];
    let started = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.split('-').next())
        .and_then(|prefix| prefix.parse::<u64>().ok())
        .ok_or("the backup file name has no start time")?;
    backup::check(path, started, space, None, std::slice::from_ref(id)).map_err(text)
}

#[tokio::test]
#[ignore = "restores a probe in ANYHERD_TEST_SPACE; needs a running Anytype"]
async fn restore_brings_a_test_archived_probe_out_of_the_bin() {
    if super::helpers::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return;
    }
    let live = connect();
    let _data = DataHome::new("restore").await;

    let probe = live.create_probe().await;
    let outcome = match &probe {
        Ok(probe) => restore_round_trip(&live, probe).await,
        Err(error) => Err(error.clone()),
    };
    // Cleanup runs even when the round trip failed; its result is checked below.
    let cleanup = match &probe {
        Ok(probe) => live.purge(probe).await,
        Err(_) => Ok(()),
    };
    outcome.expect("restore brings the probe back out of the Bin");
    cleanup.expect("cleanup leaves no probe in the Bin");
}

#[tokio::test]
#[ignore = "permanently deletes a probe in ANYHERD_TEST_SPACE after a backup; needs a running Anytype"]
async fn delete_for_good_backs_up_and_removes_a_test_archived_probe() {
    if super::helpers::skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return;
    }
    let live = connect();
    let data = DataHome::new("delete").await;

    let probe = live.create_probe().await;
    let outcome = match &probe {
        Ok(probe) => delete_round_trip(&live, probe, &data).await,
        Err(error) => Err(error.clone()),
    };
    // Cleanup runs even when the round trip failed; its result is checked below.
    let cleanup = match &probe {
        Ok(probe) => live.purge(probe).await,
        Err(_) => Ok(()),
    };
    outcome.expect("delete for good backs up and removes the probe");
    cleanup.expect("cleanup leaves no probe in the Bin");
}
