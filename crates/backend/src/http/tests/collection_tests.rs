use super::*;

use anyterm_core::{ObjectId, SpaceId};

use serde_json::{json, Value};

use crate::error::BackendError;

#[tokio::test]
pub(super) async fn collection_items_read_every_page_in_stored_order() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"data":[{"id":"a","name":"A","type":"task"}],"has_more":true}"#,
                ),
                (
                    200,
                    r#"{"data":[{"id":"b","name":"B","type":"note"}],"has_more":false}"#,
                ),
            ],
        )
    });

    let items = backend_for(&base)
        .collection_items(&SpaceId::new("s1"), &ObjectId::new("c1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(items, [ObjectId::new("a"), ObjectId::new("b")]);
    assert!(requests[0]
        .starts_with("GET /v2/spaces/s1/collections/c1/objects?offset=0&limit=100 HTTP/1.1"));
    assert!(requests[1]
        .starts_with("GET /v2/spaces/s1/collections/c1/objects?offset=1&limit=100 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn create_collection_posts_the_name_and_the_item_ids() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                201,
                r#"{"id":"c2","type":"collection","etag":"e1","items":2}"#,
            )],
        )
    });

    let id = backend_for(&base)
        .create_collection(
            &SpaceId::new("s1"),
            "Work",
            &[ObjectId::new("a"), ObjectId::new("b")],
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(id, ObjectId::new("c2"));
    assert!(requests[0].starts_with("POST /v2/spaces/s1/collections HTTP/1.1"));
    let body = requests[0].split("\r\n\r\n").nth(1).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(sent, json!({ "name": "Work", "items": ["a", "b"] }));
}

#[tokio::test]
pub(super) async fn create_collection_refuses_more_than_1000_items_before_any_request() {
    let items: Vec<ObjectId> = (0..1001).map(|n| ObjectId::new(n.to_string())).collect();
    let result = backend_for("http://127.0.0.1:9")
        .create_collection(&SpaceId::new("s1"), "Big", &items)
        .await;
    assert!(matches!(result, Err(BackendError::Config(_))));
}

#[tokio::test]
pub(super) async fn query_definition_reads_the_type_and_the_first_view_filters() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"id":"q1","type":"query","query_source":{"types":["task"]}}"#,
                ),
                (
                    200,
                    r#"{"data":[{"id":"v1","name":"All","filters":[{"property":"done","condition":"equal","value":false}]}],"total":1,"has_more":false}"#,
                ),
            ],
        )
    });

    let definition = backend_for(&base)
        .query_definition(&SpaceId::new("s1"), &ObjectId::new("q1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(definition.type_key, "task");
    assert_eq!(
        definition.filters,
        vec![json!({"property": "done", "condition": "equal", "value": false})]
    );
    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects/q1?include=properties"));
    assert!(requests[1].starts_with("GET /v2/spaces/s1/queries/q1/views"));
}

#[tokio::test]
pub(super) async fn create_query_posts_the_name_type_and_filters() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(201, r#"{"id":"q2","type":"query","etag":"e1"}"#)],
        )
    });
    let filters = vec![json!({"property": "done", "condition": "equal", "value": false})];

    let id = backend_for(&base)
        .create_query(&SpaceId::new("s1"), "Open", "task", &filters)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(id, ObjectId::new("q2"));
    assert!(requests[0].starts_with("POST /v2/spaces/s1/queries HTTP/1.1"));
    let body = requests[0].split("\r\n\r\n").nth(1).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(
        sent,
        json!({"name": "Open", "type": "task", "filters": filters})
    );
}
