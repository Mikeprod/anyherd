use super::*;

use anyterm_core::plan::Via;

/// A file block to `target`, as the block read gives it.
fn file_block(target: &str) -> serde_json::Value {
    serde_json::json!({ "type": "file", "object_id": target })
}

/// A page whose body holds a file block to `file` and the file's link in its markdown.
fn page_with_file(value: &str, file: &str) -> Copyable {
    let mut page = source(value, &[]);
    page.blocks = vec![file_block(file)];
    page.markdown = format!("[file](http://127.0.0.1:1/file/{file})");
    page
}

/// A file object in the source, with bytes for the copy to download.
fn file_source(value: &str) -> Copyable {
    let mut file = source(value, &[]);
    file.type_key = "file".into();
    file.name = "manual.txt".into();
    file
}

#[tokio::test]
pub(super) async fn a_page_with_a_file_block_copies_the_file_and_points_the_block_at_the_copy() {
    let fake = Fake::default();
    fake.state
        .lock()
        .unwrap()
        .files
        .insert(id("f"), b"manual".to_vec());
    let sources = [page_with_file("a", "f"), file_source("f")];
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan(&["a", "f"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await
    .unwrap();

    let copy_file = copy_named(&journal, "f");
    let copy_page = copy_named(&journal, "a");
    let written = fake
        .state
        .lock()
        .unwrap()
        .written
        .get(&id(&copy_page))
        .cloned();
    assert_eq!(written, Some(vec![file_block(&copy_file)]));
}

#[tokio::test]
pub(super) async fn a_dropped_file_block_is_left_out_of_the_copy() {
    let fake = Fake::default();
    let mut plan = plan(&["a"], &[], &[]);
    plan.dropped = vec![id("f")];
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan,
        &[id("a")],
        &[page_with_file("a", "f")],
        &[],
        1,
    )
    .await
    .unwrap();

    let copy_page = copy_named(&journal, "a");
    let written = fake
        .state
        .lock()
        .unwrap()
        .written
        .get(&id(&copy_page))
        .cloned();
    assert!(written.unwrap_or_default().is_empty());
}

#[tokio::test]
pub(super) async fn a_file_block_to_an_object_already_in_the_target_keeps_its_id() {
    let fake = Fake::default();
    let plan = plan(&["a"], &["f"], &[]);
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan,
        &[id("a")],
        &[page_with_file("a", "f")],
        &[],
        1,
    )
    .await
    .unwrap();

    let copy_page = copy_named(&journal, "a");
    let written = fake
        .state
        .lock()
        .unwrap()
        .written
        .get(&id(&copy_page))
        .cloned();
    assert_eq!(written, Some(vec![file_block("f")]));
}

#[test]
fn the_markdown_link_to_a_moved_file_points_at_its_copy() {
    let page = page_with_file("a", "f");
    let copies = BTreeMap::from([(id("f"), id("new-f"))]);

    let text = copy_markdown(&plan(&["a", "f"], &[], &[]), &page, &copies).unwrap();

    assert!(text.contains("/file/new-f)"), "{text}");
    assert!(!text.contains("/file/f)"), "{text}");
}

#[test]
fn a_file_block_is_a_plain_dependency_of_its_page() {
    let page = page_with_file("a", "f");

    let vias = crate::input::vias_of(&page);

    assert!(vias.contains(&(id("f"), Via::FileBlock)));
}

#[tokio::test]
pub(super) async fn a_file_copy_gets_no_property_writes_and_verifies() {
    let fake = Fake::default();
    fake.state
        .lock()
        .unwrap()
        .files
        .insert(id("f"), b"manual".to_vec());
    let mut file = file_source("f");
    // The file's inverse link to the page: a system-managed property, not written.
    file.references.insert("backlinks".into(), vec![id("a")]);
    let sources = [page_with_file("a", "f"), file];
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan(&["a", "f"], &[], &[]),
        &[id("a")],
        &sources,
        &[],
        1,
    )
    .await
    .unwrap();

    let copy_file = copy_named(&journal, "f");
    let written = fake
        .state
        .lock()
        .unwrap()
        .refs
        .keys()
        .any(|(owner, _)| owner == &id(&copy_file));
    assert!(!written, "no property of a file copy is written");
}
