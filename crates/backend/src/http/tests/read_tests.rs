use super::*;

use anyherd_core::{ObjectId, PropertyValue, SpaceId};

#[tokio::test]
pub(super) async fn object_markdown_requests_the_md_format_and_returns_the_text() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r##"{"etag":"e","id":"o1","type":"task","markdown":"# Title\n\nBody text"}"##,
            )],
        )
    });

    let markdown = backend_for(&base)
        .object_markdown(&SpaceId::new("s1"), &anyherd_core::ObjectId::new("o1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(markdown, "# Title\n\nBody text");
    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects/o1?format=md HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn object_properties_map_plain_values_and_skip_unset_ones() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"id":"o1","type":"task","properties":{"done":true,"description":"spike","due":null,"n":2}}"#,
            )],
        )
    });

    let values = backend_for(&base)
        .object_properties(&SpaceId::new("s1"), &ObjectId::new("o1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(values.get("done"), Some(&PropertyValue::Checkbox(true)));
    assert_eq!(
        values.get("description"),
        Some(&PropertyValue::Text("spike".into()))
    );
    assert_eq!(values.get("n"), Some(&PropertyValue::Number(2.0)));
    assert!(!values.contains_key("due"), "null means not set");
    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects/o1?include=properties HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn type_property_keys_come_from_the_type_document() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"kind":"object_type","type_settings":{"property_definitions":[{"property":"done","format":"checkbox"},{"property":"status","format":"select"}]}}"#,
            )],
        )
    });

    let keys = backend_for(&base)
        .type_property_keys(&SpaceId::new("s1"), "task")
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(keys, ["done", "status"]);
    assert!(requests[0].starts_with("GET /v2/spaces/s1/types/task HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn object_emoji_icon_reads_the_top_level_icon() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"id":"o1","type":"page","icon":{"format":"emoji","emoji":"📰"}}"#,
            )],
        )
    });

    let icon = backend_for(&base)
        .object_emoji_icon(&SpaceId::new("s1"), &ObjectId::new("o1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(icon, Some("📰".to_owned()));
    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects/o1 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn type_id_is_the_top_level_id_of_the_type_document() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"id":"bafytype","kind":"object_type","type_settings":{}}"#,
            )],
        )
    });

    let id = crate::Backend::type_id(&backend_for(&base), &SpaceId::new("s1"), "task")
        .await
        .unwrap();

    assert_eq!(id, Some("bafytype".to_owned()));
    let requests = server.join().unwrap();
    assert!(requests[0].starts_with("GET /v2/spaces/s1/types/task HTTP/1.1"));
}
