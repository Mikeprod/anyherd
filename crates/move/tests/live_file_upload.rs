//! Live probe: what id does an upload get when the space already holds a file with the same
//! bytes or the same name? Ignored by default. It writes only to `ANYTERM_TARGET_SPACE`, names
//! every file with the marker `upload-probe-<stamp>`, and deletes each distinct id it got back.
//! It prints the ids and asserts nothing: the answer goes into `docs/API-NOTES.md`.

mod common;

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use anyterm_backend::Backend;
use anyterm_core::ObjectId;
use common::{live_backend, Sweep, TestResult};

#[tokio::test]
#[ignore = "writes to ANYTERM_TARGET_SPACE; needs a running Anytype"]
async fn an_upload_of_the_same_bytes_prints_the_ids_it_gets() -> TestResult {
    if common::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let (source, target, backend) = live_backend()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let marker = format!("upload-probe-{stamp}");
    let _sweep = Sweep::from_env(&[&source, &target], marker.clone())?;

    let name = format!("{marker}.txt");
    let other_name = format!("{marker}-other.txt");
    let bytes = format!("upload probe {stamp}\n").into_bytes();
    let other_bytes = format!("upload probe other {stamp}\n").into_bytes();

    let first = backend.upload_file(&target, &name, &bytes).await?;
    let same_again = backend.upload_file(&target, &name, &bytes).await?;
    let other_name_same_bytes = backend.upload_file(&target, &other_name, &bytes).await?;
    let same_name_other_bytes = backend.upload_file(&target, &name, &other_bytes).await?;

    println!("first upload:                 {first}");
    println!("same name, same bytes:        {same_again}");
    println!("other name, same bytes:       {other_name_same_bytes}");
    println!("same name, other bytes:       {same_name_other_bytes}");

    let distinct: BTreeSet<ObjectId> = [
        first,
        same_again,
        other_name_same_bytes,
        same_name_other_bytes,
    ]
    .into_iter()
    .collect();
    println!("distinct ids: {}", distinct.len());
    for id in &distinct {
        backend.delete_object(&target, id, true).await?;
    }
    Ok(())
}
