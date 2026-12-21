use super::*;

use std::collections::BTreeSet;

use anyterm_core::{ObjectId, SpaceId};

use serde_json::Value;

/// A page that the list endpoint says is not the last one: one request, and the
/// offset of the next page is the number of rows received so far.
#[tokio::test]
pub(super) async fn a_middle_page_asks_for_the_next_offset_only() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"id":"o1","name":"Task"}],"has_more":true}"#,
            )],
        )
    });

    let page = backend_for(&base)
        .objects_page(&SpaceId::new("s1"), None, 0)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(page.items.len(), 1);
    assert_eq!(page.next, Some(1));
    assert_eq!(requests.len(), 1);
    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects?offset=0&limit=100 HTTP/1.1"));
}

/// The last page of the list endpoint also carries the unlisted types, found by
/// one search each, and says the list is complete.
#[tokio::test]
pub(super) async fn the_last_page_adds_the_unlisted_types_and_ends_the_list() {
    let (listener, base) = crate::test_server::bind();
    let empty = (200, r#"{"data":[],"has_more":false}"#);
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"data":[{"id":"o2","name":"Call","type":"task"}],"has_more":false}"#,
                ),
                empty,
                empty,
                empty,
            ],
        )
    });

    let page = backend_for(&base)
        .objects_page(&SpaceId::new("s1"), None, 100)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(page.next, None);
    assert_eq!(page.items.len(), 1);
    assert_eq!(requests.len(), 4);
    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects?offset=100&limit=100 HTTP/1.1"));
}

/// A type filter pages through the search, with the type in the body.
#[tokio::test]
pub(super) async fn a_typed_page_pages_through_the_search() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"id":"o1","name":"Task","type":"task"}],"has_more":true}"#,
            )],
        )
    });

    let page = backend_for(&base)
        .objects_page(&SpaceId::new("s1"), Some("task"), 0)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(page.next, Some(1));
    assert!(requests[0].starts_with("POST /v2/spaces/s1/search?offset=0&limit=100 HTTP/1.1"));
    assert!(requests[0].contains(r#""type":"task""#));
}

#[tokio::test]
pub(super) async fn objects_are_tagged_with_the_requested_space() {
    let (listener, base) = crate::test_server::bind();
    let empty = (200, r#"{"data":[],"has_more":false}"#);
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"data":[{"id":"o1","name":"Task"}],"has_more":false}"#,
                ),
                empty,
                empty,
                empty,
            ],
        )
    });

    let objects = backend_for(&base)
        .objects(&SpaceId::new("s1"), None)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].id.as_str(), "o1");
    assert_eq!(objects[0].space, SpaceId::new("s1"));
    assert!(requests[0].starts_with("GET /v2/spaces/s1/objects?offset=0&limit=100 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn the_template_filter_reads_the_templates_endpoint() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"id":"t1","name":"manual-template","template_for":"task"}],"has_more":false}"#,
            )],
        )
    });

    let objects = backend_for(&base)
        .objects(&SpaceId::new("s1"), Some("template"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(objects.len(), 1);
    assert_eq!(objects[0].id.as_str(), "t1");
    assert_eq!(objects[0].name, "manual-template");
    assert_eq!(objects[0].template_for.as_deref(), Some("task"));
    assert_eq!(objects[0].type_key, "template");
    assert!(requests[0].starts_with("GET /v2/spaces/s1/templates?offset=0&limit=100 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn the_full_list_adds_files_collections_and_queries_once_each() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"data":[{"id":"o1","name":"Task"}],"has_more":false}"#,
                ),
                // The file search also returns o1: it must not be listed twice.
                (
                    200,
                    r#"{"data":[{"id":"f1","name":"Doc","type":"file"},{"id":"o1","name":"Task","type":"task"}],"has_more":false}"#,
                ),
                (200, r#"{"data":[],"has_more":false}"#),
                (
                    200,
                    r#"{"data":[{"id":"q1","name":"Open","type":"query"}],"has_more":false}"#,
                ),
            ],
        )
    });

    let objects = backend_for(&base)
        .objects(&SpaceId::new("s1"), None)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    let ids: Vec<&str> = objects.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["o1", "f1", "q1"]);
    assert_eq!(objects[1].type_key, "file");
    assert_eq!(requests.len(), 4);
    assert!(requests[1].starts_with("POST /v2/spaces/s1/search"));
}

#[tokio::test]
pub(super) async fn type_filter_uses_the_space_search_with_the_type_in_the_body() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"id":"o2","name":"Call"}],"has_more":false}"#,
            )],
        )
    });

    let objects = backend_for(&base)
        .objects(&SpaceId::new("s1"), Some("task"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(objects[0].id.as_str(), "o2");
    assert!(requests[0].starts_with("POST /v2/spaces/s1/search?offset=0&limit=100 HTTP/1.1"));
    assert!(requests[0].contains(r#""type":"task""#));
}

#[tokio::test]
pub(super) async fn the_bin_is_a_space_search_for_archived_objects() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"id":"b1","name":"Old note","type":"note"}],"has_more":false}"#,
            )],
        )
    });

    let objects = backend_for(&base)
        .archived_objects(&SpaceId::new("s1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(objects[0].id.as_str(), "b1");
    assert_eq!(objects[0].type_key, "note");
    assert!(requests[0].starts_with("POST /v2/spaces/s1/search?offset=0&limit=100 HTTP/1.1"));
    assert!(requests[0].contains(r#""filter":"is_archived=true""#));
    assert!(!requests[0].contains(r#""type""#));
}

#[tokio::test]
pub(super) async fn types_come_from_the_space_types_path() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"key":"task","name":"Task"}],"has_more":false}"#,
            )],
        )
    });

    let types = backend_for(&base).types(&SpaceId::new("s1")).await.unwrap();
    let requests = server.join().unwrap();

    assert_eq!(types[0].key, "task");
    assert_eq!(types[0].name, "Task");
    assert!(requests[0].starts_with("GET /v2/spaces/s1/types?offset=0&limit=100 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn properties_come_from_the_space_properties_path() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"key":"done","name":"Done","format":"checkbox"}],"has_more":false}"#,
            )],
        )
    });

    let props = backend_for(&base)
        .properties(&SpaceId::new("s1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(props[0].key, "done");
    assert_eq!(props[0].format, "checkbox");
    assert!(requests[0].starts_with("GET /v2/spaces/s1/properties?offset=0&limit=100 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn referrers_searches_an_or_of_contains_on_each_key() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"data":[{"id":"o2","name":"Task two","type":"task"},{"id":"o1","name":"Self","type":"task"}],"has_more":false}"#,
            )],
        )
    });
    let keys = BTreeSet::from(["linked_projects".to_owned(), "assignee".to_owned()]);

    let found = backend_for(&base)
        .referrers(&SpaceId::new("s1"), &ObjectId::new("o1"), &keys)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(found.len(), 1, "the object itself is not its own referrer");
    assert_eq!(found[0].name, "Task two");
    assert!(requests[0].starts_with("POST /v2/spaces/s1/search"));
    let body = &requests[0][requests[0].find("\r\n\r\n").unwrap() + 4..];
    let sent: Value = serde_json::from_str(body).unwrap();
    let terms = &sent["filters"][0]["filters"];
    assert_eq!(sent["filters"][0]["operator"], "or");
    assert_eq!(terms[0]["property"], "assignee");
    assert_eq!(terms[0]["condition"], "contains");
    assert_eq!(terms[0]["value"], "o1");
    assert_eq!(terms[1]["property"], "linked_projects");
}
