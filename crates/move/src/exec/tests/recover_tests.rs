use super::*;

use std::collections::BTreeMap;

use anyterm_core::PropertyValue;

use super::super::recover::stamp;

/// The start time of the crashed run's intents, in seconds since 1970.
const AT: u64 = 1_800_000_000;

/// Plants an object in the target, as a crashed create would leave it: a task
/// with the given name, body, creation time and origin.
fn plant(fake: &Fake, value: &str, name: &str, body: &str, created: &str, origin: &str) {
    let mut state = fake.state.lock().unwrap();
    state.nodes.insert(
        id(value),
        Node {
            id: id(value),
            space: SpaceId::new("dst"),
            name: name.into(),
            type_key: "task".into(),
            refs: Vec::new(),
        },
    );
    state.bodies.insert(id(value), body.to_owned());
    state.props.insert(
        id(value),
        BTreeMap::from([
            (
                "created_date".to_owned(),
                PropertyValue::Text(created.to_owned()),
            ),
            ("origin".to_owned(), PropertyValue::Text(origin.to_owned())),
        ]),
    );
}

fn intent_at(old: &str, at: u64) -> Record {
    Record::CopyIntent {
        old: old.into(),
        type_key: "task".into(),
        at,
    }
}

async fn recover_run(
    fake: &Fake,
    journal: &mut Vec<Record>,
    plan: &Plan,
    sources: &[Copyable],
    records: &[Record],
    confirmed: &[ObjectId],
) -> Result<Report, ExecError> {
    run_confirmed(fake, journal, plan, &[], sources, records, confirmed, 1).await
}

fn adopted_record(old: &str, new: &str) -> Record {
    Record::Adopted {
        old: old.into(),
        new: new.into(),
    }
}

#[tokio::test]
pub(super) async fn one_unlogged_match_is_adopted_and_nothing_is_created() {
    let fake = Fake::default();
    plant(&fake, "p1", "a", "", &stamp(AT + 10), "api");
    let sources = [source("a", &[])];
    let records = [intent_at("a", AT)];
    let mut journal = Vec::new();

    let report = recover_run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &sources,
        &records,
        &[],
    )
    .await
    .expect("the run adopts the match");

    assert_eq!(report.adopted, 1);
    assert!(fake.created().is_empty(), "nothing is created");
    assert!(
        journal.contains(&adopted_record("a", "p1")),
        "the adoption is logged: {journal:?}"
    );
    assert!(
        !journal
            .iter()
            .any(|record| matches!(record, Record::Copy { .. } | Record::CopyIntent { .. })),
        "no copy record is written for the adopted object"
    );
}

#[tokio::test]
pub(super) async fn an_unlogged_copy_with_no_match_is_copied_again() {
    let fake = Fake::default();
    let sources = [source("a", &[])];
    let records = [intent_at("a", AT)];
    let mut journal = Vec::new();

    let report = recover_run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &sources,
        &records,
        &[],
    )
    .await
    .expect("the run copies the object again");

    assert_eq!(report.adopted, 0);
    assert_eq!(fake.created(), ["a"]);
}

#[tokio::test]
pub(super) async fn two_unlogged_matches_stop_the_run_before_any_write() {
    let fake = Fake::default();
    plant(&fake, "p1", "a", "", &stamp(AT + 10), "api");
    plant(&fake, "p2", "a", "", &stamp(AT + 20), "api");
    let sources = [source("a", &[])];
    let records = [intent_at("a", AT)];
    let mut journal = Vec::new();

    let result = recover_run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &sources,
        &records,
        &[],
    )
    .await;

    assert!(
        matches!(
            &result,
            Err(ExecError::AmbiguousRecovery { old, candidates })
                if old == "a" && candidates.len() == 2
        ),
        "the run stops and names both: {result:?}"
    );
    assert!(journal.is_empty(), "nothing is logged: {journal:?}");
    assert!(fake.created().is_empty(), "nothing is created");
}

#[tokio::test]
pub(super) async fn objects_outside_the_window_or_not_made_by_the_api_are_not_matches() {
    let fake = Fake::default();
    // Created before the window (five minutes before the intent), by the API.
    plant(
        &fake,
        "early",
        "a",
        "Made by hand.",
        &stamp(AT - 400),
        "api",
    );
    // Created inside the window, but by a person in the app.
    plant(
        &fake,
        "typed",
        "a",
        "Made by hand.",
        &stamp(AT + 10),
        "user",
    );
    let sources = [source("a", &[])];
    let records = [intent_at("a", AT)];
    let mut journal = Vec::new();

    // The copy's body differs from both, so neither is reused, and the same-named
    // objects make the duplicate check ask: the move is confirmed here.
    let report = recover_run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &sources,
        &records,
        &[id("a")],
    )
    .await
    .expect("the copy is made once the duplicate is confirmed");

    assert_eq!(report.adopted, 0);
    assert_eq!(fake.created(), ["a"]);
}

#[tokio::test]
pub(super) async fn an_object_already_named_by_a_copy_is_not_a_match() {
    let fake = Fake::default();
    // The copy of `a` is `p1`, named `a` as the move requires. `b` has the same
    // name, so `p1` would be a candidate for `b` unless the log's copies exclude it.
    plant(&fake, "p1", "a", "", &stamp(AT + 10), "api");
    let sources = [
        source("a", &[]),
        Copyable {
            icon: None,
            name: "a".into(),
            markdown: "Second body.".into(),
            blocks: markdown_blocks("Second body."),
            ..source("b", &[])
        },
    ];
    let records = [
        intent_at("a", AT),
        Record::Copy {
            old: "a".into(),
            new: "p1".into(),
        },
        intent_at("b", AT),
    ];
    let mut journal = Vec::new();

    let report = recover_run(
        &fake,
        &mut journal,
        &plan(&["a", "b"], &[], &[]),
        &sources,
        &records,
        &[id("b")],
    )
    .await
    .expect("b is copied, not matched to a's copy");

    assert_eq!(report.adopted, 0);
    assert_eq!(fake.created(), ["a"], "only b is created");
}

#[tokio::test]
pub(super) async fn an_unlogged_copy_without_a_time_stops_the_run() {
    let fake = Fake::default();
    plant(&fake, "p1", "a", "", &stamp(AT + 10), "api");
    let sources = [source("a", &[])];
    let records = [intent_at("a", 0)];
    let mut journal = Vec::new();

    let result = recover_run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &sources,
        &records,
        &[],
    )
    .await;

    assert!(
        matches!(&result, Err(ExecError::Unfinished(ids)) if ids == &["a"]),
        "a log without times is not matched: {result:?}"
    );
    assert!(journal.is_empty());
    assert!(fake.created().is_empty());
}
