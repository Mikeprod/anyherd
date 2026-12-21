use super::*;

use std::time::{Duration, Instant};

use reqwest::header::HeaderValue;

use crate::auth::ApiKey;
use crate::error::BackendError;
use crate::http::pacing::{retry_after_seconds, Pacer, RetryPolicy};

/// A policy with no waits, so a test that retries does not sleep.
fn quick(max_attempts: u32) -> RetryPolicy {
    RetryPolicy {
        burst: 1000,
        per_second: 1000.0,
        max_attempts,
        first_wait: Duration::ZERO,
        longest_wait: Duration::ZERO,
    }
}

fn backend_with(base: &str, policy: RetryPolicy) -> HttpBackend {
    let key = ApiKey::new("test-key").unwrap();
    HttpBackend::with_policy(base, "2025-11-08", &key, policy).unwrap()
}

#[test]
fn the_wait_doubles_and_is_capped() {
    let policy = RetryPolicy::default();
    assert_eq!(policy.wait_before(1, None), Duration::from_secs(1));
    assert_eq!(policy.wait_before(2, None), Duration::from_secs(2));
    assert_eq!(policy.wait_before(3, None), Duration::from_secs(4));
    assert_eq!(policy.wait_before(40, None), policy.longest_wait);
}

#[test]
fn retry_after_raises_the_wait_but_not_past_the_cap() {
    let policy = RetryPolicy::default();
    let ten = Some(Duration::from_secs(10));
    assert_eq!(policy.wait_before(1, ten), Duration::from_secs(10));
    // A shorter Retry-After does not cut the backoff short.
    assert_eq!(
        policy.wait_before(3, Some(Duration::ZERO)),
        Duration::from_secs(4)
    );
    let huge = Some(Duration::from_secs(600));
    assert_eq!(policy.wait_before(1, huge), policy.longest_wait);
}

#[test]
fn retry_after_is_read_as_seconds_only() {
    let seven = HeaderValue::from_static("7");
    assert_eq!(
        retry_after_seconds(Some(&seven)),
        Some(Duration::from_secs(7))
    );
    let date = HeaderValue::from_static("Wed, 21 Oct 2026 07:28:00 GMT");
    assert_eq!(retry_after_seconds(Some(&date)), None);
    assert_eq!(retry_after_seconds(None), None);
}

#[tokio::test]
async fn the_bucket_allows_a_burst_then_refills_at_the_rate() {
    // Two tokens at once, then one token every 50 ms (20 per second).
    let pacer = Pacer::new(2, 20.0);
    let start = Instant::now();
    pacer.turn().await;
    pacer.turn().await;
    assert!(start.elapsed() < Duration::from_millis(40));
    pacer.turn().await;
    assert!(start.elapsed() >= Duration::from_millis(45));
}

#[tokio::test]
async fn reads_are_not_paced() {
    // One token, refilled once a second: a paced second read would wait about a second.
    let policy = RetryPolicy {
        burst: 1,
        per_second: 1.0,
        ..quick(1)
    };
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(200, r#"{"data":[],"has_more":false}"#); 2])
    });

    let backend = backend_with(&base, policy);
    let start = Instant::now();
    backend.spaces().await.unwrap();
    backend.spaces().await.unwrap();
    let requests = server.join().unwrap();

    assert_eq!(requests.len(), 2);
    assert!(start.elapsed() < Duration::from_millis(500));
}

#[tokio::test]
async fn a_429_is_sent_again_and_then_succeeds() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (429, r#"{"message":"rate limited"}"#),
                (200, r#"{"data":[],"has_more":false}"#),
            ],
        )
    });

    let spaces = backend_with(&base, quick(6)).spaces().await.unwrap();
    let requests = server.join().unwrap();

    assert!(spaces.is_empty());
    assert_eq!(requests.len(), 2);
}

#[tokio::test]
async fn the_last_429_is_reported_after_max_attempts() {
    let (listener, base) = crate::test_server::bind();
    let server =
        std::thread::spawn(move || crate::test_server::serve(listener, vec![(429, "{}"); 3]));

    let error = backend_with(&base, quick(3)).spaces().await.unwrap_err();
    let requests = server.join().unwrap();

    assert!(matches!(error, BackendError::Status { status: 429, .. }));
    assert_eq!(requests.len(), 3);
}
