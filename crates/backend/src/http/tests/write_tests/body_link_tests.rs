use super::*;

use anyherd_core::body_link::LinkStyle;
use anyherd_core::{ObjectId, SpaceId};

use serde_json::{json, Value};

use crate::error::BackendError;

#[tokio::test]
pub(super) async fn place_body_link_inserts_the_link_before_the_token_and_deletes_the_token() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"id":"o1","blocks":[{"id":"p1","type":"paragraph","text":"Intro"},{"id":"t1","type":"paragraph","text":"ANYHERD-BODY-LINK-0"}]}"#,
                ),
                (200, r#"{"etag":"e1","diff_stats":{},"warnings":[]}"#),
            ],
        )
    });

    backend_for(&base)
        .place_body_link(
            &SpaceId::new("s1"),
            &ObjectId::new("o1"),
            "ANYHERD-BODY-LINK-0",
            &ObjectId::new("t2"),
            &LinkStyle::default(),
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects/o1?include=blocks "));
    assert!(requests[1].starts_with("PATCH /v2/spaces/s1/objects/o1 HTTP/1.1"));
    let body = &requests[1][requests[1].find('{').unwrap()..];
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(sent["ops"][0]["op"], "insert_blocks");
    assert_eq!(sent["ops"][0]["before"], "t1");
    assert_eq!(
        sent["ops"][0]["blocks"],
        json!([{ "type": "link", "object_id": "t2" }])
    );
    assert_eq!(sent["ops"][1], json!({ "op": "delete_block", "id": "t1" }));
}

#[tokio::test]
pub(super) async fn place_body_link_sends_the_card_style_the_source_block_had() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"id":"o1","blocks":[{"id":"t1","type":"paragraph","text":"ANYHERD-BODY-LINK-0"}]}"#,
                ),
                (200, r#"{"etag":"e1","diff_stats":{},"warnings":[]}"#),
            ],
        )
    });
    let style = LinkStyle {
        card_style: Some("card".into()),
        icon_size: Some("small".into()),
    };

    backend_for(&base)
        .place_body_link(
            &SpaceId::new("s1"),
            &ObjectId::new("o1"),
            "ANYHERD-BODY-LINK-0",
            &ObjectId::new("t2"),
            &style,
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();

    let body = &requests[1][requests[1].find('{').unwrap()..];
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(
        sent["ops"][0]["blocks"],
        json!([{ "type": "link", "object_id": "t2", "card_style": "card", "icon_size": "small" }])
    );
}

#[tokio::test]
pub(super) async fn place_body_link_does_nothing_when_the_link_is_already_there() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"id":"o1","blocks":[{"id":"l1","type":"link","object_id":"t2"}]}"#,
            )],
        )
    });

    backend_for(&base)
        .place_body_link(
            &SpaceId::new("s1"),
            &ObjectId::new("o1"),
            "ANYHERD-BODY-LINK-0",
            &ObjectId::new("t2"),
            &LinkStyle::default(),
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(requests.len(), 1, "a rerun writes nothing: {requests:?}");
}

#[tokio::test]
pub(super) async fn place_body_link_refuses_when_there_is_no_token_and_no_link() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(200, r#"{"id":"o1","blocks":[]}"#)])
    });

    let result = backend_for(&base)
        .place_body_link(
            &SpaceId::new("s1"),
            &ObjectId::new("o1"),
            "ANYHERD-BODY-LINK-0",
            &ObjectId::new("t2"),
            &LinkStyle::default(),
        )
        .await;
    let requests = server.join().unwrap();

    assert!(matches!(result, Err(BackendError::MissingBlock(_))));
    assert_eq!(requests.len(), 1);
}
