use super::*;

use anyterm_backend::{ApiKey, HttpBackend};

use anyterm_core::{ObjectId, SpaceId};

use anyterm_move::log::{parse, Record};

use anyterm_move::SourceAction;

use super::{copy_objects, unix_seconds};

/// `GET` on an object: 200 while it exists, 410 once it is deleted for good.
async fn status_of(
    client: &reqwest::Client,
    url: &str,
    key: &str,
    space: &str,
    id: &ObjectId,
) -> u16 {
    client
        .get(format!("{url}/v2/spaces/{space}/objects/{id}"))
        .bearer_auth(key)
        .header("Anytype-Version", VERSION)
        .send()
        .await
        .expect("send the read")
        .status()
        .as_u16()
}

/// The checks of a permanent move. Returns the first one that fails, so the
/// caller can still clean up.
#[allow(clippy::too_many_arguments)]
async fn check_permanent(
    client: &reqwest::Client,
    url: &str,
    key: &str,
    source: &str,
    target: &str,
    originals: &[ObjectId],
    copies: &[ObjectId],
    result: &Result<anyterm_move::Report, String>,
    log_text: &str,
) -> Result<(), String> {
    let report = result
        .as_ref()
        .map_err(|error| format!("the move failed: {error}"))?;
    let backup = report
        .backup
        .clone()
        .ok_or("the report names no backup: the backup did not run")?;
    expect(
        backup.exists(),
        "the backup file is on disk before the delete",
    )?;

    let mut deleted = Vec::new();
    for record in parse(log_text).map_err(|error| error.to_string())? {
        if let Record::Delete { id, permanent } = record {
            expect(permanent, "every delete in this run is logged as permanent")?;
            deleted.push(id);
        }
    }
    for original in originals {
        expect(
            deleted.contains(&original.to_string()),
            "each original has a Delete record",
        )?;
        let status = status_of(client, url, key, source, original).await;
        expect(status == 410, "each original is gone for good (410)")?;
    }
    for copy in copies {
        let status = status_of(client, url, key, target, copy).await;
        expect(status == 200, "each copy is in the target (200)")?;
    }
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE and ANYTERM_TARGET_SPACE and deletes the originals for good; needs a running Anytype"]
pub(super) async fn the_permanent_move_deletes_the_originals_for_good_after_the_backup() {
    if super::helpers::skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]) {
        return;
    }
    let [source, target, key] = require_env([
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]);
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let client = reqwest::Client::new();
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone()).unwrap()).unwrap();
    let (source_id, target_id) = (SpaceId::new(source.clone()), SpaceId::new(target.clone()));
    let _data = own_data_home("permanent").await;

    let stamp = unix_seconds();
    let a = create_probe(
        &client,
        &url,
        &source,
        &key,
        &format!("move-live-permanent-{stamp}-a"),
    )
    .await;
    let b = create_probe(
        &client,
        &url,
        &source,
        &key,
        &format!("move-live-permanent-{stamp}-b"),
    )
    .await;
    let originals = [a.clone(), b.clone()];
    let roots = originals.to_vec();
    let (plan, _) = anyterm_move::input::build_plan(&backend, &source_id, &target_id, &roots)
        .await
        .unwrap();
    let (log, result) = copy_objects(
        &backend,
        &source_id,
        &plan,
        &roots,
        &[],
        &Default::default(),
        unix_seconds(),
        SourceAction::Permanent,
        &mut |_: usize, _: usize| {},
    )
    .await;
    println!("move log: {log}");

    // The copies come from the log this run wrote. A failed run may leave no log.
    let log_text = std::fs::read_to_string(&log).unwrap_or_default();
    let copies = copies_in_log(&log_text);

    let checks = check_permanent(
        &client, &url, &key, &source, &target, &originals, &copies, &result, &log_text,
    )
    .await;

    remove_probes(&client, &url, &key, &source, &target, &originals, &copies).await;

    checks.expect("the permanent move backs up, copies and deletes the originals for good");
}

/// The copies the log names. A failed run may leave no log, which names none.
fn copies_in_log(log_text: &str) -> Vec<ObjectId> {
    parse(log_text)
        .unwrap_or_default()
        .iter()
        .filter_map(|record| match record {
            Record::Copy { new, .. } => Some(ObjectId::new(new.clone())),
            _ => None,
        })
        .collect()
}

/// Copies are removed as the other live tests remove theirs. An original is removed
/// only if it still exists, which happens when a check failed.
async fn remove_probes(
    client: &reqwest::Client,
    url: &str,
    key: &str,
    source: &str,
    target: &str,
    originals: &[ObjectId],
    copies: &[ObjectId],
) {
    for copy in copies {
        delete_probe(client, url, target, key, copy).await;
    }
    for original in originals {
        if status_of(client, url, key, source, original).await != 410 {
            delete_probe(client, url, source, key, original).await;
        }
    }
}
