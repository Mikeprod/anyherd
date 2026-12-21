//! Live timing and completeness check of the object list paging. It creates
//! `ANYTERM_BENCH_COUNT` objects (default 101; 500 for the full timing) in `ANYTERM_TEST_SPACE`, reads the
//! space's list page by page and in one go, prints the timings, then deletes the
//! objects it made, permanently. It writes, but only inside the scratch space
//! (CLAUDE.md rule 1).
//!
//! Run only when asked:
//!     cargo test -p anyterm-backend --test live_paging -- --ignored --nocapture
//!
//! Needs `ANYTERM_API_KEY` and `ANYTERM_TEST_SPACE`. Without them the test is skipped if it is unset. `ANYTERM_BENCH_COUNT` must be at least 101, so the list
//! spans more than one page.
//!
//! The test fails when a page is larger than 100, when paging does not end, or when
//! an object it made is missing from the paged list. The timings are printed for
//! you to read; they are not asserted, since the speed depends on the machine.

mod common;
use common::skip_unless_set;
use std::collections::{BTreeMap, HashSet};
use std::time::Instant;

use anyterm_backend::{ApiKey, Backend, HttpBackend};
use anyterm_core::{ObjectId, SpaceId};

type TestResult = Result<(), Box<dyn std::error::Error>>;

const VERSION: &str = "2025-11-08";
const MIN_COUNT: usize = 101;
/// The default is the least that spans two pages. Each create and each delete is a write,
/// and writes are paced at one per second, so the default takes about 2.5 minutes and 500
/// objects about 16 minutes.
const DEFAULT_COUNT: usize = MIN_COUNT;
const PAGE_LIMIT: usize = 100;
const MAX_PAGES: usize = 1000;
const NAME_PREFIX: &str = "manual-v1-bench-";
/// Permanent deletes are tried this many times before a cleanup step is reported.
const DELETE_ATTEMPTS: u32 = 3;

/// Fails, naming the first variable that is unset.
fn env_config() -> Result<(String, String, String), String> {
    let space = required("ANYTERM_TEST_SPACE")?;
    let key = required("ANYTERM_API_KEY")?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    Ok((url, space, key))
}

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .map_err(|_| format!("{name} is unset: load the live environment, see docs/LIVE-TESTS.md"))
}

fn object_count() -> Result<usize, String> {
    let count = match std::env::var("ANYTERM_BENCH_COUNT") {
        Ok(raw) => raw
            .parse()
            .map_err(|_| format!("ANYTERM_BENCH_COUNT must be a number, got '{raw}'"))?,
        Err(_) => DEFAULT_COUNT,
    };
    if count < MIN_COUNT {
        return Err(format!(
            "ANYTERM_BENCH_COUNT is {count}; use at least {MIN_COUNT} so the list spans two pages"
        ));
    }
    Ok(count)
}

/// Creates the objects, pushing each id to `ids` as it is made, so a failure
/// part way still leaves the made ones to clean up.
async fn make_objects(
    backend: &HttpBackend,
    space: &SpaceId,
    count: usize,
    ids: &mut Vec<ObjectId>,
) -> Result<(), String> {
    for n in 0..count {
        let name = format!("{NAME_PREFIX}{n:04}");
        let id = backend
            .create_object(space, "task", &name, "", &BTreeMap::new())
            .await
            .map_err(|e| format!("creating {name} failed after {n} objects: {e}"))?;
        ids.push(id);
    }
    Ok(())
}

/// Deletes each object permanently, in one step; the objects were made by this key, so
/// the API allows it (`docs/API-NOTES.md`, "Bin"). Returns the ids that could not be
/// removed, with the error, so the caller can report them.
async fn remove_objects(backend: &HttpBackend, space: &SpaceId, ids: &[ObjectId]) -> Vec<String> {
    let mut failures = Vec::new();
    for id in ids {
        if let Err(error) = delete_with_retry(backend, space, id).await {
            failures.push(format!("{id}: {error}"));
        }
    }
    failures
}

/// Tries a permanent delete up to `DELETE_ATTEMPTS` times. A connection error or a
/// server error can pass on the next try, and the run must not leave an object behind
/// for one dropped request. The last error is returned when every try fails.
async fn delete_with_retry(
    backend: &HttpBackend,
    space: &SpaceId,
    id: &ObjectId,
) -> Result<(), anyterm_backend::BackendError> {
    for attempt in 1..DELETE_ATTEMPTS {
        match backend.delete_object(space, id, true).await {
            Ok(()) => return Ok(()),
            Err(error) => {
                println!("delete of {id} failed on attempt {attempt}: {error}");
                tokio::time::sleep(std::time::Duration::from_secs(u64::from(attempt))).await;
            }
        }
    }
    backend.delete_object(space, id, true).await
}

/// Times the first page, then the whole paged walk, then one full list read.
/// Checks each page's size, that paging ends, and that every object made is listed.
async fn measure(backend: &HttpBackend, space: &SpaceId, made: &[ObjectId]) -> Result<(), String> {
    let started = Instant::now();
    let first = backend
        .objects_page(space, None, 0)
        .await
        .map_err(|e| e.to_string())?;
    println!(
        "first page: {} objects in {} ms, next offset {:?}",
        first.items.len(),
        started.elapsed().as_millis(),
        first.next
    );
    check_page_size(first.items.len())?;

    let walk = Instant::now();
    let mut seen: HashSet<ObjectId> = HashSet::new();
    let mut pages = 0usize;
    let mut next = Some(0usize);
    while let Some(offset) = next {
        if pages >= MAX_PAGES {
            return Err(format!("paging did not end after {MAX_PAGES} pages"));
        }
        let page = backend
            .objects_page(space, None, offset)
            .await
            .map_err(|e| e.to_string())?;
        check_page_size(page.items.len())?;
        seen.extend(page.items.into_iter().map(|item| item.id));
        next = page.next;
        pages += 1;
    }
    println!(
        "paged walk: {pages} pages, {} distinct objects, {} ms",
        seen.len(),
        walk.elapsed().as_millis()
    );

    let missing: Vec<String> = made
        .iter()
        .filter(|id| !seen.contains(*id))
        .map(|id| id.to_string())
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{} of the {} objects made are missing from the paged list, e.g. {:?}",
            missing.len(),
            made.len(),
            &missing[..missing.len().min(5)]
        ));
    }

    let full = Instant::now();
    let all = backend
        .objects(space, None)
        .await
        .map_err(|e| e.to_string())?;
    println!(
        "one-go read (the Bin and move flows use this): {} objects in {} ms",
        all.len(),
        full.elapsed().as_millis()
    );
    Ok(())
}

fn check_page_size(len: usize) -> Result<(), String> {
    if len > PAGE_LIMIT {
        return Err(format!(
            "a page held {len} objects; the limit is {PAGE_LIMIT}"
        ));
    }
    Ok(())
}

#[tokio::test]
#[ignore = "SLOW (about 2.5 min): writes 101 objects to ANYTERM_TEST_SPACE, paced at 1 write/s; needs a running Anytype"]
async fn object_list_paging_is_timed_in_the_scratch_space() -> TestResult {
    if skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (url, space, key) = env_config()?;
    let count = object_count()?;
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key)?)?;
    let scratch = SpaceId::new(space.clone());

    let mut made = Vec::new();
    let creation = make_objects(&backend, &scratch, count, &mut made).await;
    println!("created {} of {count} objects in {space}", made.len());

    let outcome = match creation {
        Ok(()) => measure(&backend, &scratch, &made).await,
        Err(error) => Err(error),
    };

    // Clean up even when the measurement failed, then report both.
    let cleanup = remove_objects(&backend, &scratch, &made).await;
    if !cleanup.is_empty() {
        return Err(format!(
            "cleanup had {} failed steps, objects are named {NAME_PREFIX}*: {cleanup:?}",
            cleanup.len()
        )
        .into());
    }
    println!("removed the {} objects made", made.len());
    outcome.map_err(Into::into)
}
