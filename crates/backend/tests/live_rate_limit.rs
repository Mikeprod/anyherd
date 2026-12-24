//! Live probes of the local API's request limit. The read test checks that reads are
//! not limited; the write test measures the write limit, which is the only place a 429
//! is expected. Two tests:
//!
//! - `the_request_limit_is_measured_with_reads` lists spaces with `limit=1` 500 times,
//!   unpaced. Reads only. It fails on any 429, printing its `Retry-After` and body.
//! - `the_write_limit_is_measured_in_the_scratch_space` creates tasks in
//!   `ANYHERD_TEST_SPACE` and reports the same things for writes. It also asks whether a
//!   read is limited straight after a write 429. Every object it creates is deleted permanently, and the test fails if any of them cannot be removed.
//!
//! Both send their requests with no pacing and no retry, so the limit shows as the API
//! gives it. The documented limit is a burst of 60, then one request per second
//! (`https://developers.anytype.io/docs/guides/fundamentals/rate-limits`). The numbers
//! are printed for you to read. A test fails only on an error. Finding no 429 is a result,
//! not a failure: the write test passes and prints that no write limit was observed.
//!
//! Run only when asked. It takes several minutes:
//!     cargo test -p anyherd-backend --test `live_rate_limit` -- --ignored --nocapture
//!
//! Needs `ANYHERD_API_KEY`. The write test also needs `ANYHERD_TEST_SPACE`, the scratch
//! space. `ANYHERD_URL` is optional (default <http://127.0.0.1:31009>).

mod common;
use common::skip_unless_set;
use std::time::{Duration, Instant};

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, RETRY_AFTER};
use reqwest::StatusCode;
use serde_json::{json, Value};

const VERSION: &str = "2025-11-08";
/// The pause before each burst, so the bucket is full. The documented burst refills at one per second.
const IDLE_BEFORE_BURST: Duration = Duration::from_secs(60);
/// Unpaced reads the read test sends. A 429 among them fails it.
const READ_COUNT: usize = 500;
/// Unpaced creates to send before giving up on finding a 429.
const WRITE_CAP: usize = 150;
/// The longest wait for a request to succeed again after a 429.
const RECOVERY_TIMEOUT: Duration = Duration::from_secs(300);
const POLL: Duration = Duration::from_millis(250);
/// The spacings tried after recovery, in milliseconds, and the requests sent at each.
const SPACINGS_MS: [u64; 3] = [1000, 500, 250];
const TRIES: usize = 10;
/// The name of every object the write test creates, so a sweep can find them.
const NAME_PREFIX: &str = "manual-v1-ratelimit-";

type TestResult = Result<(), Box<dyn std::error::Error>>;

enum Reply {
    /// A success, with the `id` of the body when there is one.
    Ok(Option<String>),
    Limited {
        retry_after: Option<String>,
        body: String,
    },
    Other(StatusCode),
}

struct Probe {
    client: reqwest::Client,
    url: String,
}

impl Probe {
    fn new(url: String, key: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut authorization = HeaderValue::from_str(&format!("Bearer {key}"))
            .map_err(|_| "ANYHERD_API_KEY is not a valid header value")?;
        authorization.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, authorization);
        headers.insert("anytype-version", HeaderValue::from_static(VERSION));
        let client = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(10))
            .build()?;
        Ok(Self { client, url })
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> reqwest::Result<Reply> {
        let response = request.send().await?;
        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get(RETRY_AFTER)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            let body: String = response.text().await?.chars().take(200).collect();
            return Ok(Reply::Limited { retry_after, body });
        }
        if status.is_success() {
            let body = response.text().await?;
            let id = serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|value| value["id"].as_str().map(str::to_owned));
            return Ok(Reply::Ok(id));
        }
        Ok(Reply::Other(status))
    }

    /// One read of the space list with `limit=1`. Nothing is written.
    async fn read(&self) -> reqwest::Result<Reply> {
        let url = format!("{}/v2/spaces?limit=1", self.url);
        self.send(self.client.get(url)).await
    }

    /// One task created in `space`, with the given name.
    async fn create(&self, space: &str, name: &str) -> reqwest::Result<Reply> {
        let url = format!("{}/v2/spaces/{space}/objects", self.url);
        let body = json!({ "type": "task", "name": name, "template": "none" });
        self.send(self.client.post(url).json(&body)).await
    }
}

/// Fails, naming the variable, when a required variable is unset.
fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .map_err(|_| format!("{name} is unset: load the live environment, see docs/LIVE-TESTS.md"))
}

fn env_config() -> Result<(String, String), String> {
    let key = required("ANYHERD_API_KEY")?;
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    Ok((url, key))
}

/// Polls with creates until one succeeds, records the object it made, and returns how long
/// that took.
async fn wait_for_create(
    probe: &Probe,
    space: &str,
    made: &mut Vec<String>,
) -> Result<Duration, String> {
    let started = Instant::now();
    loop {
        match probe
            .create(space, &name_for(made.len()))
            .await
            .map_err(|e| e.to_string())?
        {
            Reply::Ok(id) => {
                made.push(id.ok_or("a create reply had no object id")?);
                return Ok(started.elapsed());
            }
            Reply::Limited { .. } => {}
            Reply::Other(status) => return Err(format!("unexpected status {status}")),
        }
        if started.elapsed() >= RECOVERY_TIMEOUT {
            return Err(format!("no create succeeded within {RECOVERY_TIMEOUT:?}"));
        }
        tokio::time::sleep(POLL).await;
    }
}

fn name_for(index: usize) -> String {
    format!("{NAME_PREFIX}{index:04}")
}

/// Unpaced reads of the space list. Reads are not rate limited at this rate: a live
/// run sent 500 with no 429 (docs/API-NOTES.md, "Rate limit, live"). So a 429
/// here fails the test, and the message carries its `Retry-After` and body, so the
/// source can be identified. A 429 is expected only from the write benchmark.
#[tokio::test]
#[ignore = "reads the space list 500 times unpaced; fails on any 429"]
async fn the_request_limit_is_measured_with_reads() -> TestResult {
    if skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (url, key) = env_config()?;
    let probe = Probe::new(url, &key)?;

    let started = Instant::now();
    for sent in 0..READ_COUNT {
        match probe
            .read()
            .await
            .map_err(|e| format!("the request failed before the API answered: {e}"))?
        {
            Reply::Ok(_) => {}
            Reply::Limited { retry_after, body } => {
                return Err(format!(
                    "a read got a 429 after {sent} reads in {} ms: Retry-After {retry_after:?}, body {body:?}. Reads are not limited at this rate; identify the source before changing this test",
                    started.elapsed().as_millis()
                )
                .into())
            }
            Reply::Other(status) => return Err(format!("unexpected status {status}").into()),
        }
    }
    println!(
        "{READ_COUNT} unpaced reads succeeded in {} ms, no 429",
        started.elapsed().as_millis()
    );
    Ok(())
}

/// Creates until the first 429, then measures recovery and the sustained rate. If no 429 comes
/// within `WRITE_CAP` creates, it reports that no write limit was observed. Every object
/// made is pushed to `made`, so the caller can remove them whatever happens here.
async fn measure_writes(probe: &Probe, space: &str, made: &mut Vec<String>) -> Result<(), String> {
    let started = Instant::now();
    let mut successes = 0usize;
    let (retry_after, body) = loop {
        if successes >= WRITE_CAP {
            println!(
                "no 429 after {WRITE_CAP} unpaced creates: no write limit observed on this app"
            );
            return Ok(());
        }
        match probe
            .create(space, &name_for(made.len()))
            .await
            .map_err(|e| e.to_string())?
        {
            Reply::Ok(id) => {
                made.push(id.ok_or("a create reply had no object id")?);
                successes += 1;
            }
            Reply::Limited { retry_after, body } => break (retry_after, body),
            Reply::Other(status) => return Err(format!("unexpected status {status}")),
        }
    };
    println!(
        "write burst: {successes} creates succeeded in {} ms before the first 429",
        started.elapsed().as_millis()
    );
    println!("write 429: Retry-After {retry_after:?}, body {body:?}");

    match probe.read().await.map_err(|e| e.to_string())? {
        Reply::Ok(_) => println!("a read right after the write 429 succeeded"),
        Reply::Limited { .. } => println!("a read right after the write 429 also got a 429"),
        Reply::Other(status) => println!("a read right after the write 429 got {status}"),
    }

    let recovery = wait_for_create(probe, space, made).await?;
    println!(
        "first create after the 429 succeeded after {} ms",
        recovery.as_millis()
    );

    for spacing_ms in SPACINGS_MS {
        wait_for_create(probe, space, made).await?;
        let mut limited = 0usize;
        for _ in 0..TRIES {
            tokio::time::sleep(Duration::from_millis(spacing_ms)).await;
            match probe
                .create(space, &name_for(made.len()))
                .await
                .map_err(|e| e.to_string())?
            {
                Reply::Ok(id) => made.push(id.ok_or("a create reply had no object id")?),
                Reply::Limited { .. } => limited += 1,
                Reply::Other(status) => return Err(format!("unexpected status {status}")),
            }
        }
        println!("write spacing {spacing_ms} ms: {limited} of {TRIES} creates got a 429");
    }
    Ok(())
}

/// Sends a request, waiting a second and sending it again while the API answers 429.
async fn send_patiently(
    probe: &Probe,
    make: impl Fn() -> reqwest::RequestBuilder,
) -> Result<Reply, String> {
    let started = Instant::now();
    loop {
        match probe.send(make()).await.map_err(|e| e.to_string())? {
            Reply::Limited { .. } if started.elapsed() < RECOVERY_TIMEOUT => {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            Reply::Limited { .. } => return Err("still rate limited".into()),
            reply => return Ok(reply),
        }
    }
}

/// Deletes each object permanently, in one step; the objects were made by this key, so
/// the API allows it (`docs/API-NOTES.md`, "Bin"). Returns the ids and the error for each
/// delete that failed.
async fn remove_all(probe: &Probe, space: &str, ids: &[String]) -> Vec<String> {
    let mut failures = Vec::new();
    for id in ids {
        let step = format!(
            "{}/v2/spaces/{space}/objects/{id}?permanent=true",
            probe.url
        );
        let result = send_patiently(probe, || probe.client.delete(step.clone())).await;
        match result {
            Ok(Reply::Ok(_)) => {}
            Ok(Reply::Other(status)) => failures.push(format!("{id}: {status}")),
            Ok(Reply::Limited { .. }) => failures.push(format!("{id}: rate limited")),
            Err(error) => failures.push(format!("{id}: {error}")),
        }
    }
    failures
}

#[tokio::test]
#[ignore = "SLOW (several minutes): probes the write limit by creating objects in ANYHERD_TEST_SPACE"]
async fn the_write_limit_is_measured_in_the_scratch_space() -> TestResult {
    if skip_unless_set(&["ANYHERD_TEST_SPACE", "ANYHERD_API_KEY"]) {
        return Ok(());
    }
    let (url, key) = env_config()?;
    let space = required("ANYHERD_TEST_SPACE")?;
    let probe = Probe::new(url, &key)?;
    let mut made: Vec<String> = Vec::new();

    println!("pausing {IDLE_BEFORE_BURST:?} so the burst is full");
    tokio::time::sleep(IDLE_BEFORE_BURST).await;

    let outcome = measure_writes(&probe, &space, &mut made).await;

    // Clean up even when the measurement failed, then report both.
    let failures = remove_all(&probe, &space, &made).await;
    println!(
        "{} objects made; {} delete steps failed",
        made.len(),
        failures.len()
    );
    if !failures.is_empty() {
        return Err(format!(
            "{} delete steps failed; the objects are named {NAME_PREFIX}*: {failures:?}",
            failures.len()
        )
        .into());
    }
    outcome.map_err(Into::into)
}
