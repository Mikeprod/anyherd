//! Write-burst benchmark for the local API's write limit. A tool, not a test: `cargo test`
//! does not run it, and the live tests do not depend on it.
//!
//! It waits, then creates tasks in `ANYHERD_TEST_SPACE` with no pacing and no retry, until
//! the first 429, the cap, or the time limit. It then deletes every object it made,
//! permanently, and prints the counts and the create latency. Objects are named
//! `bench-write-burst-<run>-<index>`, where `<run>` is the run's start time in seconds.
//! Search for that prefix to find the objects of a run.
//!
//!     cargo run -p anyherd-backend --example write_burst -- --cap 300 --idle-secs 60
//!     cargo run -p anyherd-backend --example write_burst -- --cap 0 --timeout-secs 600
//!
//! Options: `--cap N` stops after N creates (default 150; `0` means no cap), `--idle-secs S`
//! waits before the burst so the limit's bucket is full (default 60), `--timeout-secs S` stops
//! the burst after S seconds (default 300). Needs `ANYHERD_API_KEY` and `ANYHERD_TEST_SPACE`,
//! the scratch space. `ANYHERD_URL` is optional (default <http://127.0.0.1:31009>).

use std::error::Error;
use std::time::{Duration, Instant};

use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, RETRY_AFTER};
use reqwest::StatusCode;
use serde_json::{json, Value};

const VERSION: &str = "2025-11-08";
const NAME_PREFIX: &str = "bench-write-burst-";
const DEFAULT_CAP: usize = 150;
const DEFAULT_IDLE_SECS: u64 = 60;
const DEFAULT_TIMEOUT_SECS: u64 = 300;
const DEFAULT_URL: &str = "http://127.0.0.1:31009";

type BoxError = Box<dyn Error>;

struct Options {
    /// `None` means no cap: the time limit ends the burst.
    cap: Option<usize>,
    idle: Duration,
    timeout: Duration,
}

enum Reply {
    Ok(Option<String>),
    Limited {
        retry_after: Option<String>,
        body: String,
    },
    Other(StatusCode, String),
}

enum Stop {
    Limited {
        retry_after: Option<String>,
        body: String,
    },
    Cap,
    TimedOut,
    Failed(String),
}

struct Probe {
    client: reqwest::Client,
    url: String,
}

impl Probe {
    fn new(url: String, key: &str) -> Result<Self, BoxError> {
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

    /// Sends one request with no retry. A 429 is returned, not waited on.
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
        let body: String = response.text().await?.chars().take(200).collect();
        Ok(Reply::Other(status, body))
    }

    /// One task created in `space`, with the given name.
    async fn create(&self, space: &str, name: &str) -> reqwest::Result<Reply> {
        let url = format!("{}/v2/spaces/{space}/objects", self.url);
        let body = json!({ "type": "task", "name": name, "template": "none" });
        self.send(self.client.post(url).json(&body)).await
    }

    /// Deletes one object permanently. Only objects this run made are passed in.
    async fn delete(&self, space: &str, id: &str) -> reqwest::Result<Reply> {
        let url = format!("{}/v2/spaces/{space}/objects/{id}?permanent=true", self.url);
        self.send(self.client.delete(url)).await
    }
}

fn parse_options(args: impl Iterator<Item = String>) -> Result<Options, BoxError> {
    let mut cap = Some(DEFAULT_CAP);
    let mut idle = DEFAULT_IDLE_SECS;
    let mut timeout = DEFAULT_TIMEOUT_SECS;
    let mut args = args;
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--cap" => {
                let n: usize = value.parse()?;
                cap = if n == 0 { None } else { Some(n) };
            }
            "--idle-secs" => idle = value.parse()?,
            "--timeout-secs" => timeout = value.parse()?,
            other => return Err(format!("unknown option {other}").into()),
        }
    }
    Ok(Options {
        cap,
        idle: Duration::from_secs(idle),
        timeout: Duration::from_secs(timeout),
    })
}

/// Reads the URL, key and scratch space from the environment. The key is never printed.
fn env_config() -> Result<(String, String, String), BoxError> {
    let url = std::env::var("ANYHERD_URL").unwrap_or_else(|_| DEFAULT_URL.to_owned());
    let key = std::env::var("ANYHERD_API_KEY").map_err(|_| "ANYHERD_API_KEY is not set")?;
    let space = std::env::var("ANYHERD_TEST_SPACE").map_err(|_| "ANYHERD_TEST_SPACE is not set")?;
    Ok((url, key, space))
}

/// The name of object `index` in the run stamped `run`, so one run can be found on its own.
fn name_for(run: &str, index: usize) -> String {
    format!("{NAME_PREFIX}{run}-{index:05}")
}

/// The start time of a run, in seconds since the Unix epoch.
fn run_stamp() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
        .to_string()
}

/// Creates until a stop condition. Each created id is pushed to `made`, and its latency to `latencies`.
async fn burst(
    probe: &Probe,
    space: &str,
    run: &str,
    options: &Options,
    made: &mut Vec<String>,
    latencies: &mut Vec<Duration>,
) -> Stop {
    let started = Instant::now();
    loop {
        if options.cap.is_some_and(|cap| made.len() >= cap) {
            return Stop::Cap;
        }
        if started.elapsed() >= options.timeout {
            return Stop::TimedOut;
        }
        let begun = Instant::now();
        match probe.create(space, &name_for(run, made.len())).await {
            Ok(Reply::Ok(Some(id))) => {
                latencies.push(begun.elapsed());
                made.push(id);
            }
            Ok(Reply::Ok(None)) => return Stop::Failed("a create reply had no object id".into()),
            Ok(Reply::Limited { retry_after, body }) => return Stop::Limited { retry_after, body },
            Ok(Reply::Other(status, body)) => return Stop::Failed(format!("{status}: {body}")),
            Err(error) => return Stop::Failed(error.to_string()),
        }
    }
}

fn report_burst(made: usize, latencies: &[Duration], stop: &Stop, elapsed: Duration) {
    match stop {
        Stop::Limited { retry_after, body } => println!(
            "first 429 after {made} creates in {} ms: Retry-After {retry_after:?}, body {body:?}",
            elapsed.as_millis()
        ),
        Stop::Cap => println!(
            "no 429 in {made} creates (cap reached) in {} ms",
            elapsed.as_millis()
        ),
        Stop::TimedOut => println!(
            "no 429 in {made} creates before the time limit ({} ms)",
            elapsed.as_millis()
        ),
        Stop::Failed(message) => println!("stopped by an error after {made} creates: {message}"),
    }
    if let Some(median) = median(latencies) {
        let slowest = latencies.iter().max().copied().unwrap_or_default();
        println!(
            "create latency: median {} ms, slowest {} ms",
            median.as_millis(),
            slowest.as_millis()
        );
    }
}

fn median(latencies: &[Duration]) -> Option<Duration> {
    let mut sorted = latencies.to_vec();
    sorted.sort();
    sorted.get(sorted.len() / 2).copied()
}

/// Deletes each object permanently. Returns one line for each delete that failed.
async fn remove_all(probe: &Probe, space: &str, ids: &[String]) -> Vec<String> {
    let mut failures = Vec::new();
    for id in ids {
        match probe.delete(space, id).await {
            Ok(Reply::Ok(_)) => {}
            Ok(Reply::Other(status, body)) => failures.push(format!("{id}: {status} {body}")),
            Ok(Reply::Limited { body, .. }) => failures.push(format!("{id}: rate limited {body}")),
            Err(error) => failures.push(format!("{id}: {error}")),
        }
    }
    failures
}

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    let options = parse_options(std::env::args().skip(1))?;
    let (url, key, space) = env_config()?;
    let probe = Probe::new(url, &key)?;

    println!("pausing {:?} so the burst is full", options.idle);
    tokio::time::sleep(options.idle).await;

    let mut made: Vec<String> = Vec::new();
    let mut latencies: Vec<Duration> = Vec::new();
    let started = Instant::now();
    let run = run_stamp();
    let stop = burst(&probe, &space, &run, &options, &mut made, &mut latencies).await;
    report_burst(made.len(), &latencies, &stop, started.elapsed());

    // Remove what was made even when the burst stopped on an error.
    let failures = remove_all(&probe, &space, &made).await;
    println!(
        "{} objects made; {} permanent deletes failed",
        made.len(),
        failures.len()
    );
    for failure in &failures {
        println!("  delete failed: {failure}");
    }
    if let Stop::Failed(message) = stop {
        return Err(format!("the burst stopped on an error: {message}").into());
    }
    if !failures.is_empty() {
        return Err(format!("{} permanent deletes failed", failures.len()).into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> impl Iterator<Item = String> {
        list.iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>()
            .into_iter()
    }

    #[test]
    fn the_defaults_cap_at_150_creates() {
        let options = parse_options(args(&[])).unwrap();
        assert_eq!(options.cap, Some(DEFAULT_CAP));
        assert_eq!(options.idle, Duration::from_secs(DEFAULT_IDLE_SECS));
        assert_eq!(options.timeout, Duration::from_secs(DEFAULT_TIMEOUT_SECS));
    }

    #[test]
    fn a_cap_of_zero_means_no_cap() {
        let options = parse_options(args(&["--cap", "0", "--timeout-secs", "600"])).unwrap();
        assert_eq!(options.cap, None);
        assert_eq!(options.timeout, Duration::from_secs(600));
    }

    #[test]
    fn an_unknown_option_is_refused() {
        assert!(parse_options(args(&["--pace", "1000"])).is_err());
    }

    #[test]
    fn the_median_is_the_middle_latency() {
        let values = [30, 10, 20].map(Duration::from_millis);
        assert_eq!(median(&values), Some(Duration::from_millis(20)));
        assert_eq!(median(&[]), None);
    }
}
