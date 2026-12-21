//! Live check of move step 0: creates a probe type and property in the scratch
//! space, reads them back, then archives both. It writes, but only inside the
//! spaces named by `ANYTERM_TEST_SPACE` and `ANYTERM_TARGET_SPACE` (CLAUDE.md rule 1).
//! Every probe key and plural name carries a per-run stamp, so a probe left over
//! from an earlier run can never collide with this one. Each probe is archived and
//! then deleted permanently.
//!
//! Run only when asked:
//!     cargo test -p anyterm-backend --test `live_schema` -- --ignored --nocapture
//!
//! Needs `ANYTERM_API_KEY` and `ANYTERM_TEST_SPACE`. Without them the test is skipped if it is unset.

mod common;
use anyterm_backend::{apply_schema_steps, plan_type_creation, ApiKey, Backend, HttpBackend};
use anyterm_core::schema::{check_type, creation_steps, PropertyDef, TypeCheck};
use anyterm_core::SpaceId;
use common::skip_unless_set;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const VERSION: &str = "2025-11-08";

fn required(name: &str) -> Result<String, String> {
    std::env::var(name)
        .map_err(|_| format!("{name} is unset: load the live environment, see docs/LIVE-TESTS.md"))
}

/// A per-run stamp for probe keys and plural names. Milliseconds, so two tests in
/// the same second still get different names.
fn probe_stamp() -> Result<String, Box<dyn std::error::Error>> {
    Ok(std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_millis()
        .to_string())
}

/// Archives a type or a property, then deletes it permanently. A key that is
/// already gone counts as deleted.
async fn delete_schema(
    client: &reqwest::Client,
    url: &str,
    space: &str,
    key: &str,
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    for suffix in ["", "?permanent=true"] {
        let response = client
            .delete(format!("{url}/v2/spaces/{space}/{path}{suffix}"))
            .bearer_auth(key)
            .header("Anytype-Version", VERSION)
            .send()
            .await?;
        let status = response.status();
        let gone = status == reqwest::StatusCode::NOT_FOUND || status == reqwest::StatusCode::GONE;
        if !(status.is_success() || gone) {
            return Err(format!("delete {path}{suffix}: {status}").into());
        }
    }
    Ok(())
}

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE; needs a running Anytype"]
async fn step_zero_creates_a_type_and_property_in_the_scratch_space() -> TestResult {
    if skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return Ok(());
    }
    let key = required("ANYTERM_API_KEY")?;
    let space = required("ANYTERM_TEST_SPACE")?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone())?)?;
    let space_id = SpaceId::new(space.clone());

    let stamp = probe_stamp()?;
    let type_key = format!("move_probe_type_{stamp}");
    let prop_key = format!("move_probe_done_{stamp}");

    let source = vec![PropertyDef::new(prop_key.as_str(), "checkbox")];
    let space_props: Vec<PropertyDef> = backend
        .properties(&space_id)
        .await?
        .into_iter()
        .map(|p| PropertyDef::new(&p.key, &p.format))
        .collect();
    let check = check_type(&source, None);
    assert_eq!(check, TypeCheck::Absent);
    let steps = creation_steps(&type_key, "Move probe", &source, &check, &space_props)?;
    println!("steps: {steps:?}");

    let applied = apply_schema_steps(&backend, &space_id, &steps).await;
    let read_back = backend.type_property_defs(&space_id, &type_key).await;

    // Report the creation result before cleanup, so an archive failure cannot hide it.
    println!("apply result: {applied:?}");
    // Cleanup runs whatever the result, so a failed check still deletes the probes.
    // The type goes first, because it lists the property.
    let client = reqwest::Client::new();
    let removed_type =
        delete_schema(&client, &url, &space, &key, &format!("types/{type_key}")).await;
    let removed_prop = delete_schema(
        &client,
        &url,
        &space,
        &key,
        &format!("properties/{prop_key}"),
    )
    .await;

    removed_type?;
    removed_prop?;
    applied?;
    assert_eq!(read_back?, source);
    Ok(())
}

/// Read-only: plans step 0 for `task` from the test space into the target space.
/// The two scratch spaces hold the same `task` type, so nothing is to create.
#[tokio::test]
#[ignore = "reads two live spaces; needs a running Anytype"]
async fn planning_the_task_type_reads_and_creates_nothing() -> TestResult {
    if skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]) {
        return Ok(());
    }
    let key = required("ANYTERM_API_KEY")?;
    let source = required("ANYTERM_TEST_SPACE")?;
    let target = required("ANYTERM_TARGET_SPACE")?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key)?)?;

    let steps = plan_type_creation(
        &backend,
        &SpaceId::new(source),
        &SpaceId::new(target),
        "task",
    )
    .await?;
    assert_eq!(steps, Ok(vec![]));
    Ok(())
}

/// What the section probe reads back: each type's definitions and plural name, the
/// source's first.
type ProbeReadBack = (
    Vec<PropertyDef>,
    Vec<PropertyDef>,
    Option<String>,
    Option<String>,
);

/// Creates the probe type in the source, copies it to the target with step 0, and
/// reads both types back.
async fn copy_section_probe(
    backend: &HttpBackend,
    source: &SpaceId,
    target: &SpaceId,
    type_key: &str,
    plural: &str,
    probe: &[PropertyDef],
) -> Result<ProbeReadBack, String> {
    for def in probe {
        backend
            .create_property(source, &def.key, &def.format)
            .await
            .map_err(|error| error.to_string())?;
    }
    backend
        .create_type(source, type_key, "Move probe sections", probe, Some(plural))
        .await
        .map_err(|error| error.to_string())?;
    let source_defs = backend
        .type_property_defs(source, type_key)
        .await
        .map_err(|error| error.to_string())?;
    let source_plural = backend
        .type_plural_name(source, type_key)
        .await
        .map_err(|error| error.to_string())?;

    let steps = plan_type_creation(backend, source, target, type_key)
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?;
    println!("steps: {steps:?}");
    apply_schema_steps(backend, target, &steps)
        .await
        .map_err(|error| error.to_string())?;
    let target_defs = backend
        .type_property_defs(target, type_key)
        .await
        .map_err(|error| error.to_string())?;
    let target_plural = backend
        .type_plural_name(target, type_key)
        .await
        .map_err(|error| error.to_string())?;
    Ok((source_defs, target_defs, source_plural, target_plural))
}

/// Live check of the section copy (DESIGN.md section 7, step 0): a probe type with a
/// `featured` and a `hidden` property is made in the scratch source, copied to the
/// scratch target, and both types are read back. The probe type and its properties
/// are deleted permanently in both spaces afterwards. It writes only inside the two
/// scratch spaces. Its keys and plural name are stamped per run, so it does not
/// depend on what an earlier run left behind.
#[tokio::test]
#[ignore = "writes to both scratch spaces; needs a running Anytype"]
async fn step_zero_keeps_each_property_section_in_the_target() -> TestResult {
    if skip_unless_set(&[
        "ANYTERM_TEST_SPACE",
        "ANYTERM_TARGET_SPACE",
        "ANYTERM_API_KEY",
    ]) {
        return Ok(());
    }
    let key = required("ANYTERM_API_KEY")?;
    let source = required("ANYTERM_TEST_SPACE")?;
    let target = required("ANYTERM_TARGET_SPACE")?;
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone())?)?;
    let (source_id, target_id) = (SpaceId::new(source.clone()), SpaceId::new(target.clone()));

    let stamp = probe_stamp()?;
    let type_key = format!("move_probe_sections_{stamp}");
    let plural = format!("Move probe section sets {stamp}");
    let probe = vec![
        PropertyDef::new(&format!("move_probe_section_done_{stamp}"), "checkbox")
            .with_section("featured"),
        PropertyDef::new(&format!("move_probe_section_due_{stamp}"), "date").with_section("hidden"),
    ];
    let result =
        copy_section_probe(&backend, &source_id, &target_id, &type_key, &plural, &probe).await;

    // Cleanup runs whatever the result, so a failed check still deletes the probes.
    // Types go first, because they list the properties.
    let client = reqwest::Client::new();
    for space in [&source, &target] {
        delete_schema(&client, &url, space, &key, &format!("types/{type_key}")).await?;
        for def in &probe {
            delete_schema(
                &client,
                &url,
                space,
                &key,
                &format!("properties/{}", def.key),
            )
            .await?;
        }
    }

    let (source_defs, target_defs, source_plural, target_plural) =
        result.map_err(|error| format!("create and copy the probe type: {error}"))?;
    assert_eq!(
        source_plural.as_deref(),
        Some(plural.as_str()),
        "the source must store the plural name it was given"
    );
    assert_eq!(
        target_plural.as_deref(),
        Some(plural.as_str()),
        "the copy must keep the plural name"
    );
    // The API adds its own built-in properties (created_date, creator, links) to a new
    // type, so each probe property is checked by its key, format and section.
    for def in &probe {
        assert!(
            source_defs.contains(def),
            "the source must store {def:?}, got {source_defs:?}"
        );
        assert!(
            target_defs.contains(def),
            "the copy must keep {def:?}, got {target_defs:?}"
        );
    }
    Ok(())
}
