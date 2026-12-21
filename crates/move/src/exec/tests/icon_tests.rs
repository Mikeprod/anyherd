use super::*;

#[tokio::test]
pub(super) async fn a_copy_gets_the_emoji_icon_of_its_source() {
    let fake = Fake::default();
    let mut iconned = source("a", &[]);
    iconned.icon = Some("\u{1F4F0}".into());
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[iconned],
        &[],
        1,
    )
    .await
    .unwrap();

    let copy_a = copy_named(&journal, "a");
    let icons = fake.state.lock().unwrap().icons.clone();
    assert_eq!(
        icons.get(&id(&copy_a)).map(String::as_str),
        Some("\u{1F4F0}")
    );
}

#[tokio::test]
pub(super) async fn a_source_without_an_icon_gets_no_icon_write() {
    let fake = Fake::default();
    let mut journal = Vec::new();

    run(
        &fake,
        &mut journal,
        &plan(&["a"], &[], &[]),
        &[id("a")],
        &[source("a", &[])],
        &[],
        1,
    )
    .await
    .unwrap();

    assert!(fake.state.lock().unwrap().icons.is_empty());
}
