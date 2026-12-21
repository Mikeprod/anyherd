use super::*;

use std::collections::BTreeMap;

use anyterm_core::{ObjectId, PropertyValue};

use crate::log::Record;

#[tokio::test]
pub(super) async fn a_same_named_object_in_the_target_stops_the_run_until_confirmed() {
    let fake = Fake::default();
    fake.seed_in_target("old-a", "a", "another body", BTreeMap::new());
    let mut journal = Vec::new();
    let plan = plan(&["a"], &[], &[]);
    let sources = [source("a", &[])];

    let refused = run(&fake, &mut journal, &plan, &[id("a")], &sources, &[], 1).await;
    assert!(matches!(refused, Err(ExecError::UnconfirmedDuplicates(ref names)) if names == "a"));
    assert!(
        fake.created().is_empty(),
        "nothing is created before the confirmation"
    );
    assert!(
        journal.is_empty(),
        "nothing is logged before the confirmation"
    );

    let report = run_confirmed(
        &fake,
        &mut journal,
        &plan,
        &[id("a")],
        &sources,
        &[],
        &[id("a")],
        1,
    )
    .await
    .unwrap();
    assert_eq!((report.copied, report.reused), (1, 0));
    assert_eq!(fake.created(), vec!["a".to_owned()]);
}

#[tokio::test]
pub(super) async fn a_check_whose_read_fails_says_which_object_it_was_for() {
    let fake = Fake {
        fail_read_of: Some("b".into()),
        ..Fake::default()
    };
    for name in ["a", "b"] {
        fake.seed(anyterm_core::plan::Node {
            id: id(name),
            space: anyterm_core::SpaceId::new("src"),
            name: name.into(),
            type_key: "task".into(),
            refs: Vec::new(),
        });
        fake.state
            .lock()
            .unwrap()
            .bodies
            .insert(id(name), String::new());
    }
    let plan = plan(&["a", "b"], &[], &[]);
    let space = anyterm_core::SpaceId::new("src");

    // The checks read the moved objects first. `b` cannot be read.
    let error = crate::input::read_sources(&fake, &space, &plan)
        .await
        .expect_err("reading b fails");
    assert!(
        matches!(&error, ExecError::OnObject { object, .. } if object == &id("b")),
        "{error:?}"
    );
    assert!(error.to_string().starts_with("b: "), "{error}");
}

#[tokio::test]
pub(super) async fn find_duplicates_lists_every_same_named_object_in_the_target() {
    let fake = Fake::default();
    fake.seed_in_target("old-1", "Project alpha", "first", BTreeMap::new());
    fake.seed_in_target("old-2", "Project alpha", "second", BTreeMap::new());
    fake.seed_in_target("old-3", "Other", "", BTreeMap::new());
    let mut moved = source("a", &[]);
    moved.name = "Project alpha".into();
    let found = find_duplicates(&fake, &plan(&["a"], &[], &[]), &[moved], &BTreeMap::new())
        .await
        .unwrap();
    assert_eq!(found.len(), 1);
    let ids: Vec<ObjectId> = found[0].existing.iter().map(|c| c.id.clone()).collect();
    assert_eq!(ids, vec![id("old-1"), id("old-2")]);
    assert_eq!(found[0].existing[0].body, "first");
}

#[tokio::test]
pub(super) async fn an_exact_match_in_the_target_is_not_a_duplicate() {
    let fake = Fake::default();
    fake.seed_in_target("old-a", "a", "", BTreeMap::new());
    let found = find_duplicates(
        &fake,
        &plan(&["a"], &[], &[]),
        &[source("a", &[])],
        &BTreeMap::new(),
    )
    .await
    .unwrap();
    assert!(
        found.is_empty(),
        "an equal object is reused, not duplicated"
    );
}

/// The API writes the title and the description into the body it reads back. A copy
/// that differs from its source only by those is still the same object, and is reused.
#[tokio::test]
pub(super) async fn a_copy_read_back_with_its_title_and_description_is_reused() {
    let fake = Fake::default();
    let description = PropertyValue::Text("live move probe a".into());
    let values = BTreeMap::from([("description".to_owned(), description.clone())]);
    fake.seed_in_target(
        "old-a",
        "a",
        "# a   \nlive move probe a   \nBody   \n",
        values.clone(),
    );
    let mut moved = source("a", &[]);
    moved.markdown = "Body".into();
    moved.blocks = markdown_blocks("Body");
    moved.scalars = values;
    let mut journal = Vec::new();

    let report = run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[moved],
        &[],
        1,
    )
    .await
    .unwrap();

    assert_eq!(report.reused, 1, "{report:?}");
    assert!(fake.created().is_empty());
}

#[tokio::test]
pub(super) async fn an_object_already_in_the_target_with_the_same_content_is_reused() {
    let fake = Fake::default();
    let mut values = BTreeMap::new();
    values.insert("done".to_owned(), PropertyValue::Checkbox(true));
    let mut moved = source("a", &[]);
    moved.scalars = values.clone();
    fake.seed_in_target("old-a", "a", "", values);
    let mut journal = Vec::new();

    let report = run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[moved],
        &[],
        1,
    )
    .await
    .unwrap();

    assert_eq!(report.reused, 1);
    assert_eq!(report.copied, 0);
    assert!(fake.created().is_empty());
    assert!(journal.contains(&Record::Reuse {
        old: "a".into(),
        new: "old-a".into(),
    }));
}

#[tokio::test]
pub(super) async fn an_object_with_other_values_in_the_target_is_copied_as_before() {
    let fake = Fake::default();
    let mut moved = source("a", &[]);
    moved
        .scalars
        .insert("done".to_owned(), PropertyValue::Checkbox(true));
    let mut other = BTreeMap::new();
    other.insert("done".to_owned(), PropertyValue::Checkbox(false));
    fake.seed_in_target("old-a", "a", "", other);
    let mut journal = Vec::new();

    let report = run_confirmed(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[moved],
        &[],
        &[id("a")],
        1,
    )
    .await
    .unwrap();

    assert_eq!(report.reused, 0);
    assert_eq!(report.copied, 1);
    assert_eq!(fake.created(), vec!["a".to_owned()]);
}

#[tokio::test]
pub(super) async fn a_rerun_reuses_a_copy_whose_body_has_a_body_link() {
    let fake = Fake::default();
    // The body as the API reads back a copy: its link block is a markdown link.
    fake.seed_in_target(
        "old-a",
        "a",
        "See\n[Spec](anytype://object?objectId=zz&spaceId=s.1)\n.",
        BTreeMap::new(),
    );
    let mut linking = source("a", &[]);
    linking.markdown = "See <link object_id=\"b\">Spec</link>.".into();
    linking.body_links = vec![id("b")];
    let found = find_duplicates(
        &fake,
        &plan(&["a", "b"], &[], &[]),
        &[linking, source("b", &[])],
        &BTreeMap::new(),
    )
    .await
    .unwrap();
    assert!(found.is_empty(), "an equal copy is reused: {found:?}");
}

/// A target file with the moved file's name and other bytes. The API refuses a file's
/// markdown export (a 500), so the fake keeps no body for it, as the API has none to give.
fn file_in_target(fake: &Fake) {
    fake.seed_in_target("old-f", "manual.txt", "", BTreeMap::new());
    let mut state = fake.state.lock().unwrap();
    state.nodes.get_mut(&id("old-f")).unwrap().type_key = "file".into();
    state.bodies.remove(&id("old-f"));
    state.files.insert(id("f"), b"source bytes".to_vec());
    state.files.insert(id("old-f"), b"target bytes".to_vec());
}

fn moved_file() -> Copyable {
    let mut moved = source("f", &[]);
    moved.type_key = "file".into();
    moved.name = "manual.txt".into();
    moved
}

#[tokio::test]
pub(super) async fn a_same_name_file_with_other_bytes_in_the_target_is_a_duplicate() {
    let fake = Fake::default();
    file_in_target(&fake);

    let found = find_duplicates(
        &fake,
        &plan(&["f"], &[], &[]),
        &[moved_file()],
        &BTreeMap::new(),
    )
    .await
    .expect("the check reads the file bytes");

    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].existing[0].id, id("old-f"));
}

/// `file_in_target`, with the target's file holding the moved file's bytes.
fn same_file_in_target_of(fake: &Fake) {
    file_in_target(fake);
    fake.state
        .lock()
        .unwrap()
        .files
        .insert(id("old-f"), b"source bytes".to_vec());
}

#[tokio::test]
pub(super) async fn a_same_name_file_with_the_same_bytes_is_reused_not_a_duplicate() {
    let fake = Fake::default();
    same_file_in_target_of(&fake);

    let matches = find_target_matches(
        &fake,
        &plan(&["f"], &[], &[]),
        &[moved_file()],
        &BTreeMap::new(),
    )
    .await
    .expect("the check reads the file bytes");

    assert!(matches.duplicates.is_empty(), "{matches:?}");
    assert_eq!(
        matches.reused_files,
        vec![ReusedFile {
            source: id("f"),
            name: "manual.txt".into(),
            existing: id("old-f"),
        }]
    );
}

#[tokio::test]
pub(super) async fn a_file_with_other_bytes_is_a_duplicate_and_not_reused() {
    let fake = Fake::default();
    file_in_target(&fake);

    let matches = find_target_matches(
        &fake,
        &plan(&["f"], &[], &[]),
        &[moved_file()],
        &BTreeMap::new(),
    )
    .await
    .unwrap();

    assert_eq!(matches.duplicates.len(), 1, "{matches:?}");
    assert!(matches.reused_files.is_empty(), "{matches:?}");
}

#[tokio::test]
pub(super) async fn a_run_reuses_a_same_bytes_file_without_asking_or_uploading() {
    let fake = Fake::default();
    same_file_in_target_of(&fake);
    let mut journal = Vec::new();

    let report = run(
        &fake,
        &mut journal,
        &plan(&["f"], &[], &[]),
        &[id("f")],
        &[moved_file()],
        &[],
        1,
    )
    .await
    .expect("a reused file needs no confirmation");

    assert_eq!((report.copied, report.reused), (0, 1));
    assert!(journal.iter().any(|record| matches!(
        record,
        Record::Reuse { old, new } if old == "f" && new == "old-f"
    )));
    assert_eq!(
        fake.state.lock().unwrap().files.len(),
        2,
        "nothing uploaded"
    );
}

#[tokio::test]
pub(super) async fn a_confirmed_file_with_other_bytes_is_uploaded() {
    let fake = Fake::default();
    file_in_target(&fake);
    let mut journal = Vec::new();

    let report = run_confirmed(
        &fake,
        &mut journal,
        &plan(&["f"], &[], &[]),
        &[id("f")],
        &[moved_file()],
        &[],
        &[id("f")],
        1,
    )
    .await
    .unwrap();

    assert_eq!((report.copied, report.reused), (1, 0));
    assert_eq!(fake.state.lock().unwrap().files.len(), 3, "one upload");
}

#[tokio::test]
pub(super) async fn a_same_name_file_in_the_target_is_refused_until_confirmed_not_failed() {
    let fake = Fake::default();
    file_in_target(&fake);
    let mut journal = Vec::new();

    let result = run(
        &fake,
        &mut journal,
        &plan(&["f"], &[], &[]),
        &[id("f")],
        &[moved_file()],
        &[],
        1,
    )
    .await;

    assert!(
        matches!(result, Err(ExecError::UnconfirmedDuplicates(ref names)) if names == "manual.txt"),
        "{result:?}"
    );
    assert!(fake.created().is_empty());
}

#[tokio::test]
pub(super) async fn a_confirmed_duplicate_is_copied_even_when_the_target_holds_an_equal_object() {
    let fake = Fake::default();
    let mut values = BTreeMap::new();
    values.insert("done".to_owned(), PropertyValue::Checkbox(true));
    let mut moved = source("a", &[]);
    moved.scalars = values.clone();
    fake.seed_in_target("old-a", "a", "", values);
    let mut journal = Vec::new();

    let report = run_confirmed(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[moved],
        &[],
        &[id("a")],
        1,
    )
    .await
    .unwrap();

    assert_eq!((report.copied, report.reused), (1, 0));
    assert_eq!(fake.created(), vec!["a".to_owned()]);
    assert!(!journal
        .iter()
        .any(|record| matches!(record, Record::Reuse { .. })));
}
