//! Cleanup for the live move tests. A `Sweep` archives and then deletes every
//! object in the given scratch spaces whose name contains its marker, when it is
//! dropped. That is at the end of the test, after a panic too, so no test leaves
//! objects behind. Only `ANYTERM_TEST_SPACE` and `ANYTERM_TARGET_SPACE` are ever
//! passed in, and the marker must be long enough to name one test's objects.
//!
//! The live environment is read here too: `require_env`, `live_env` and
//! `live_backend` panic naming the first unset variable (docs/LIVE-TESTS.md).

// Each test binary includes this module but uses only part of it.
#![allow(dead_code)]

use std::time::Duration;

use anyterm_backend::{ApiKey, HttpBackend};
use anyterm_core::SpaceId;

const VERSION: &str = "2025-11-08";
const MIN_MARKER: usize = 12;
/// Types the object list does not return (`docs/API-NOTES.md`, "Files"), found by search.
const UNLISTED_TYPES: &[&str] = &["file", "collection", "query"];

/// The result type of a live test. A failure is returned, so the test reports it
/// and its scratch objects are still swept.
pub type TestResult = Result<(), Box<dyn std::error::Error>>;

/// Reads each variable in order. Fails on the first one that is unset, naming
/// it, so a run without the environment fails instead of passing.
pub fn require_env<const N: usize>(names: [&str; N]) -> Result<[String; N], String> {
    let mut values = Vec::with_capacity(N);
    for name in names {
        values.push(std::env::var(name).map_err(|_| {
            format!("{name} is unset: load the live environment, see docs/LIVE-TESTS.md")
        })?);
    }
    values
        .try_into()
        .map_err(|_| "the environment variables do not match the names read".to_owned())
}

/// The source and target spaces, the API address and the key, all from the environment.
pub fn live_env() -> Result<(SpaceId, SpaceId, String, String), String> {
    let [source, target, key] = require_env([
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ])?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    Ok((SpaceId::new(source), SpaceId::new(target), url, key))
}

/// The source and target spaces and a backend for the live API.
pub fn live_backend() -> Result<(SpaceId, SpaceId, HttpBackend), Box<dyn std::error::Error>> {
    let (source, target, url, key) = live_env()?;
    let key = ApiKey::new(key)?;
    let backend = HttpBackend::new(&url, VERSION, &key)?;
    Ok((source, target, backend))
}

pub struct Sweep {
    url: String,
    key: String,
    spaces: Vec<String>,
    marker: String,
}

impl Sweep {
    /// Fails when `ANYTERM_API_KEY` is unset, naming it.
    pub fn from_env(spaces: &[&SpaceId], marker: String) -> Result<Self, String> {
        if marker.len() < MIN_MARKER {
            return Err(format!(
                "a marker this short could match other objects: {marker:?}"
            ));
        }
        let [key] = require_env(["ANYTERM_API_KEY"])?;
        let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
        Ok(Self {
            url,
            key,
            spaces: spaces
                .iter()
                .map(|space| space.as_str().to_owned())
                .collect(),
            marker,
        })
    }
}

impl Drop for Sweep {
    fn drop(&mut self) {
        let job = Job {
            url: self.url.clone(),
            key: self.key.clone(),
            spaces: self.spaces.clone(),
            marker: self.marker.clone(),
        };
        // Drop cannot await, and the test's runtime may be busy here, so the sweep
        // runs on its own thread with its own runtime.
        let handle =
            std::thread::spawn(move || {
                match tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                {
                    Ok(runtime) => runtime.block_on(job.run()),
                    Err(error) => eprintln!("cleanup: no runtime: {error}"),
                }
            });
        if handle.join().is_err() {
            eprintln!("cleanup: the sweep thread panicked");
        }
    }
}

struct Job {
    url: String,
    key: String,
    spaces: Vec<String>,
    marker: String,
}

impl Job {
    async fn run(self) {
        let client = reqwest::Client::new();
        for space in &self.spaces {
            let names = match self.matching(&client, space).await {
                Ok(names) => names,
                Err(error) => {
                    eprintln!("cleanup: cannot list {space}: {error}");
                    continue;
                }
            };
            for (id, name) in names {
                let gone = self.delete(&client, space, &id).await;
                eprintln!("cleanup: {space} {name} {id}: {gone}");
            }
        }
    }

    /// Objects of `space` whose name contains the marker: the listed objects, and
    /// those of the types the list leaves out (file, collection, query). Each id once.
    async fn matching(
        &self,
        client: &reqwest::Client,
        space: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let mut found = self.listed(client, space).await?;
        for type_key in UNLISTED_TYPES {
            found.extend(self.of_type(client, space, type_key).await?);
        }
        found.sort();
        found.dedup();
        Ok(found)
    }

    /// Objects of one type whose name contains the marker, found by search.
    async fn of_type(
        &self,
        client: &reqwest::Client,
        space: &str,
        type_key: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let mut found = Vec::new();
        let mut offset = 0;
        loop {
            let url = format!(
                "{}/v2/spaces/{space}/search?limit=100&offset={offset}",
                self.url
            );
            let body = serde_json::json!({
                "filters": [{ "property": "type", "condition": "equal", "value": type_key }]
            });
            let text = self.post(client, &url, &body).await?;
            let page: serde_json::Value =
                serde_json::from_str(&text).map_err(|error| error.to_string())?;
            let data = page["data"].as_array().cloned().unwrap_or_default();
            for object in &data {
                let name = object["name"].as_str().unwrap_or_default();
                if name.contains(&self.marker) {
                    let id = object["id"].as_str().unwrap_or_default();
                    found.push((id.to_owned(), name.to_owned()));
                }
            }
            if !page["has_more"].as_bool().unwrap_or(false) || data.is_empty() {
                return Ok(found);
            }
            offset += data.len();
        }
    }

    async fn post(
        &self,
        client: &reqwest::Client,
        url: &str,
        body: &serde_json::Value,
    ) -> Result<String, String> {
        let response = client
            .post(url)
            .bearer_auth(&self.key)
            .header("Anytype-Version", VERSION)
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .map_err(|error| error.to_string())?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("HTTP {}", status.as_u16()));
        }
        response.text().await.map_err(|error| error.to_string())
    }

    /// Objects of `space` from the object list whose name contains the marker, read page by page.
    async fn listed(
        &self,
        client: &reqwest::Client,
        space: &str,
    ) -> Result<Vec<(String, String)>, String> {
        let mut found = Vec::new();
        let mut offset = 0;
        loop {
            let url = format!(
                "{}/v2/spaces/{space}/objects?limit=100&offset={offset}",
                self.url
            );
            let text = self.get(client, &url).await?;
            let page: serde_json::Value =
                serde_json::from_str(&text).map_err(|error| error.to_string())?;
            let data = page["data"].as_array().cloned().unwrap_or_default();
            for object in &data {
                let name = object["name"].as_str().unwrap_or_default();
                if name.contains(&self.marker) {
                    let id = object["id"].as_str().unwrap_or_default();
                    found.push((id.to_owned(), name.to_owned()));
                }
            }
            if !page["has_more"].as_bool().unwrap_or(false) || data.is_empty() {
                return Ok(found);
            }
            offset += data.len();
        }
    }

    async fn get(&self, client: &reqwest::Client, url: &str) -> Result<String, String> {
        let response = client
            .get(url)
            .bearer_auth(&self.key)
            .header("Anytype-Version", VERSION)
            .timeout(Duration::from_secs(20))
            .send()
            .await
            .map_err(|error| error.to_string())?;
        let status = response.status();
        if !status.is_success() {
            return Err(format!("HTTP {}", status.as_u16()));
        }
        response.text().await.map_err(|error| error.to_string())
    }

    /// Archives, then deletes permanently (the Bin is not left holding test
    /// objects). Returns what happened, for the log.
    async fn delete(&self, client: &reqwest::Client, space: &str, id: &str) -> String {
        for suffix in ["", "?permanent=true"] {
            let url = format!("{}/v2/spaces/{space}/objects/{id}{suffix}", self.url);
            let response = client
                .delete(&url)
                .bearer_auth(&self.key)
                .header("Anytype-Version", VERSION)
                .timeout(Duration::from_secs(20))
                .send()
                .await;
            match response {
                // 410 Gone: already deleted, which is the goal.
                Ok(response) if response.status().as_u16() == 410 => return "already gone".into(),
                Ok(response) if response.status().is_success() => {}
                Ok(response) => {
                    let status = response.status().as_u16();
                    let body = response.text().await.unwrap_or_default();
                    return format!(
                        "HTTP {status}: {}",
                        body.chars().take(400).collect::<String>()
                    );
                }
                Err(error) => return error.to_string(),
            }
        }
        "deleted".into()
    }
}

pub fn skip_unless_set(names: &[&str]) -> bool {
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
