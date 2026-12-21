//! Keeps one client under the local API's request limit. The API allows a burst of 60
//! requests, then one per second (`https://developers.anytype.io/docs/guides/fundamentals/rate-limits`).
//! The client takes its requests from a token bucket with those values, and a 429 is
//! sent again after a wait that grows each time.

use std::time::{Duration, Instant};

use reqwest::header::HeaderValue;
use tokio::sync::Mutex;

/// The timing of one client's requests.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RetryPolicy {
    /// Requests that may be sent at once after a pause (the bucket's capacity).
    pub burst: u32,
    /// Requests the bucket refills with each second, once the burst is spent.
    pub per_second: f64,
    /// Sends for one call, the first included, while the API keeps answering 429.
    pub max_attempts: u32,
    /// The wait before the first retry. Each later retry waits twice as long.
    pub first_wait: Duration,
    /// The longest wait before a retry, whatever the server asks for.
    pub longest_wait: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            burst: 60,
            per_second: 1.0,
            max_attempts: 6,
            first_wait: Duration::from_secs(1),
            longest_wait: Duration::from_secs(30),
        }
    }
}

impl RetryPolicy {
    /// The wait before retry number `retry` (1 for the first retry): `first_wait`, doubled
    /// for each earlier retry, raised to the server's `Retry-After` when that is longer,
    /// and never more than `longest_wait`.
    pub(super) fn wait_before(&self, retry: u32, retry_after: Option<Duration>) -> Duration {
        let doublings = retry.saturating_sub(1).min(31);
        let backoff = self.first_wait.saturating_mul(1u32 << doublings);
        let wanted = retry_after.map_or(backoff, |server| server.max(backoff));
        wanted.min(self.longest_wait)
    }
}

/// The `Retry-After` value in seconds. Only the seconds form is read; an HTTP date is ignored.
pub(super) fn retry_after_seconds(value: Option<&HeaderValue>) -> Option<Duration> {
    let text = value?.to_str().ok()?.trim();
    text.parse::<u64>().ok().map(Duration::from_secs)
}

struct Bucket {
    tokens: f64,
    updated: Instant,
}

/// A token bucket shared by one client's requests: a request takes a token, and waits
/// for a refill when there is none.
pub(super) struct Pacer {
    capacity: f64,
    per_second: f64,
    bucket: Mutex<Bucket>,
}

impl Pacer {
    pub(super) fn new(burst: u32, per_second: f64) -> Self {
        let capacity = f64::from(burst);
        Self {
            capacity,
            per_second,
            bucket: Mutex::new(Bucket {
                tokens: capacity,
                updated: Instant::now(),
            }),
        }
    }

    /// Takes one token, waiting until the bucket has refilled when it is empty. The lock is
    /// held across that wait, so concurrent callers of one client take their turns in order.
    pub(super) async fn turn(&self) {
        let mut bucket = self.bucket.lock().await;
        let now = Instant::now();
        let refilled =
            bucket.tokens + now.duration_since(bucket.updated).as_secs_f64() * self.per_second;
        bucket.tokens = refilled.min(self.capacity);
        bucket.updated = now;
        if bucket.tokens < 1.0 {
            let wait = Duration::from_secs_f64((1.0 - bucket.tokens) / self.per_second);
            tokio::time::sleep(wait).await;
            // The wait refilled exactly the missing token.
            bucket.tokens = 1.0;
            bucket.updated = Instant::now();
        }
        bucket.tokens -= 1.0;
    }
}
