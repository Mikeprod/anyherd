use super::*;

use std::collections::BTreeMap;

use crate::error::BackendError;
use anyterm_core::schema::PropertyDef;
use anyterm_core::{ObjectId, PropertyValue, SpaceId};

use serde_json::Value;

mod body_link_tests;

#[tokio::test]
pub(super) async fn create_object_posts_the_shortcut_with_no_template() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(201, r#"{"id":"new1","type":"task"}"#)])
    });
    let mut properties = BTreeMap::new();
    properties.insert("done".to_owned(), PropertyValue::Checkbox(true));

    let id = backend_for(&base)
        .create_object(&SpaceId::new("s1"), "task", "Copy", "Body", &properties)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(id, ObjectId::new("new1"));
    assert!(requests[0].starts_with("POST /v2/spaces/s1/objects HTTP/1.1"));
    let body = &requests[0][requests[0].find("\r\n\r\n").unwrap() + 4..];
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(sent["type"], "task");
    assert_eq!(sent["name"], "Copy");
    assert_eq!(sent["template"], "none");
    assert_eq!(sent["markdown"], "Body");
    assert_eq!(sent["properties"]["done"], true);
}

#[tokio::test]
pub(super) async fn delete_object_sends_a_plain_delete_to_the_bin() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(200, r#"{"object":"o1"}"#)])
    });

    backend_for(&base)
        .delete_object(&SpaceId::new("s1"), &ObjectId::new("o1"), false)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert!(requests[0].starts_with("DELETE /v2/spaces/s1/objects/o1 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn delete_object_permanent_adds_the_query() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(200, r#"{"object":"o1"}"#)])
    });

    backend_for(&base)
        .delete_object(&SpaceId::new("s1"), &ObjectId::new("o1"), true)
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert!(requests[0].starts_with("DELETE /v2/spaces/s1/objects/o1?permanent=true HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn restore_object_posts_an_empty_body_to_the_restore_route() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(200, r#"{"id":"o1","type":"task"}"#)])
    });

    backend_for(&base)
        .restore_object(&SpaceId::new("s1"), &ObjectId::new("o1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();
    let body = requests[0].split("\r\n\r\n").nth(1).unwrap();

    assert!(requests[0].starts_with("POST /v2/spaces/s1/objects/o1/restore HTTP/1.1"));
    assert_eq!(body, "{}");
}

#[tokio::test]
pub(super) async fn a_403_not_created_by_this_key_is_named_as_such() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            // The 403 body Anytype returns for a permanent delete of an object made in
            // the app (docs/API-NOTES.md, "Permanent delete of an app-created object").
            vec![(
                403,
                r##"{"status":403,"code":"not_created_by_this_key","message":"permanent deletion is limited to objects this API key created, and no API key is recorded as this object's creator (created by the Anytype app or before provenance existed). Without permanent, DELETE moves it to the Bin; the app can empty the Bin.","issues":[{"path":"object_id","message":"this key may permanently delete only objects it created","hint":"probe without writing by resending with ?dry_run=true; the created_date/creator properties on a read show who created the object; without permanent, DELETE moves the object to the Bin instead","see_also":[{"query":{"dry_run":"true"}}]}]}"##,
            )],
        )
    });

    let error = backend_for(&base)
        .delete_object(&SpaceId::new("s1"), &ObjectId::new("o1"), true)
        .await
        .unwrap_err();
    server.join().unwrap();

    assert!(matches!(error, BackendError::NotCreatedByKey), "{error:?}");
}

#[tokio::test]
pub(super) async fn any_other_403_on_delete_keeps_the_status_text() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(403, r#"{"status":403,"code":"forbidden"}"#)],
        )
    });

    let error = backend_for(&base)
        .delete_object(&SpaceId::new("s1"), &ObjectId::new("o1"), true)
        .await
        .unwrap_err();
    server.join().unwrap();

    assert!(
        matches!(error, BackendError::Status { status: 403, .. }),
        "{error:?}"
    );
}

#[tokio::test]
pub(super) async fn set_references_writes_the_id_list_in_one_set_properties_op() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(200, r#"{"etag":"e1","diff_stats":{},"warnings":[]}"#)],
        )
    });

    backend_for(&base)
        .set_references(
            &SpaceId::new("s1"),
            &ObjectId::new("o1"),
            "linked_projects",
            &[ObjectId::new("a"), ObjectId::new("b")],
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert!(requests[0].starts_with("PATCH /v2/spaces/s1/objects/o1 HTTP/1.1"));
    assert!(requests[0]
        .ends_with(r#"{"ops":[{"op":"set_properties","set":{"linked_projects":["a","b"]}}]}"#));
}

#[tokio::test]
pub(super) async fn set_property_patches_one_set_properties_op() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(200, r#"{"etag":"e1","diff_stats":{},"warnings":[]}"#)],
        )
    });

    let warnings = backend_for(&base)
        .set_property(
            &SpaceId::new("s1"),
            &ObjectId::new("o1"),
            "done",
            &PropertyValue::Checkbox(true),
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert!(warnings.is_empty());
    assert!(requests[0].starts_with("PATCH /v2/spaces/s1/objects/o1 HTTP/1.1"));
    assert!(requests[0].ends_with(r#"{"ops":[{"op":"set_properties","set":{"done":true}}]}"#));
}

#[tokio::test]
pub(super) async fn set_property_returns_the_server_warnings() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                200,
                r#"{"etag":"e1","diff_stats":{},"warnings":["description is not on type task"]}"#,
            )],
        )
    });

    let warnings = backend_for(&base)
        .set_property(
            &SpaceId::new("s1"),
            &ObjectId::new("o1"),
            "description",
            &PropertyValue::Text("x".into()),
        )
        .await
        .unwrap();
    server.join().unwrap();

    assert_eq!(warnings, ["description is not on type task"]);
}

#[tokio::test]
pub(super) async fn create_type_posts_the_flat_body_with_its_property_keys() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(201, r#"{"id":"b1","key":"task","etag":"e"}"#)],
        )
    });

    backend_for(&base)
        .create_type(
            &SpaceId::new("s1"),
            "task",
            "Task",
            &[
                PropertyDef::new("done", "checkbox"),
                PropertyDef::new("due", "date").with_section("featured"),
            ],
            None,
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();
    let body = requests[0].split("\r\n\r\n").nth(1).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();

    assert!(requests[0].starts_with("POST /v2/spaces/s1/types HTTP/1.1"));
    assert_eq!(sent["api_key"], "task");
    assert_eq!(sent["name"], "Task");
    assert_eq!(sent["property_definitions"][1]["property"], "due");
    assert_eq!(sent["property_definitions"][1]["section"], "featured");
    assert!(sent["property_definitions"][0].get("section").is_none());
}

#[tokio::test]
pub(super) async fn create_type_sends_the_section_of_each_property() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(201, r#"{"id":"b1","key":"task","etag":"e"}"#)],
        )
    });

    backend_for(&base)
        .create_type(
            &SpaceId::new("s1"),
            "task",
            "Task",
            &[PropertyDef::new("last_modified_date", "date").with_section("hidden")],
            None,
        )
        .await
        .unwrap();
    let requests = server.join().unwrap();
    let body = requests[0].split("\r\n\r\n").nth(1).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();

    assert_eq!(sent["property_definitions"][0]["section"], "hidden");
}

#[tokio::test]
pub(super) async fn create_type_sends_the_plural_name_when_there_is_one() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (201, r#"{"id":"b1","key":"task","etag":"e"}"#),
                (201, r#"{"id":"b2","key":"task","etag":"e"}"#),
            ],
        )
    });

    backend_for(&base)
        .create_type(
            &SpaceId::new("s1"),
            "task",
            "Task",
            &[],
            Some("manual-types"),
        )
        .await
        .unwrap();
    backend_for(&base)
        .create_type(&SpaceId::new("s1"), "task", "Task", &[], None)
        .await
        .unwrap();
    let requests = server.join().unwrap();
    let body_of = |request: &str| -> Value {
        serde_json::from_str(request.split("\r\n\r\n").nth(1).unwrap()).unwrap()
    };

    assert_eq!(body_of(&requests[0])["plural_name"], "manual-types");
    assert!(body_of(&requests[1]).get("plural_name").is_none());
}

#[tokio::test]
pub(super) async fn add_type_property_patches_an_add_property_op() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(200, r#"{"id":"b1","key":"task","etag":"e"}"#)],
        )
    });

    backend_for(&base)
        .add_type_property(&SpaceId::new("s1"), "task", "due", "date", Some("featured"))
        .await
        .unwrap();
    let requests = server.join().unwrap();
    let body = requests[0].split("\r\n\r\n").nth(1).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();

    assert!(requests[0].starts_with("PATCH /v2/spaces/s1/types/task HTTP/1.1"));
    assert_eq!(sent["ops"][0]["op"], "add_property");
    assert_eq!(sent["ops"][0]["property"], "due");
    assert_eq!(sent["ops"][0]["format"], "date");
    assert_eq!(sent["ops"][0]["section"], "featured");
}

#[tokio::test]
pub(super) async fn create_property_sends_an_explicit_key_and_format() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(201, r#"{"id":"b2","key":"due"}"#)])
    });

    backend_for(&base)
        .create_property(&SpaceId::new("s1"), "due", "date")
        .await
        .unwrap();
    let requests = server.join().unwrap();
    let body = requests[0].split("\r\n\r\n").nth(1).unwrap();
    let sent: Value = serde_json::from_str(body).unwrap();

    assert!(requests[0].starts_with("POST /v2/spaces/s1/properties HTTP/1.1"));
    assert_eq!(sent["key"], "due");
    assert_eq!(sent["format"], "date");
}

#[tokio::test]
pub(super) async fn set_emoji_icon_patches_the_icon_emoji_property() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(200, r#"{"etag":"e"}"#)])
    });

    backend_for(&base)
        .set_emoji_icon(&SpaceId::new("s1"), &ObjectId::new("o1"), "📰")
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert!(requests[0].starts_with("PATCH /v2/spaces/s1/objects/o1 HTTP/1.1"));
    let body = &requests[0][requests[0].find("\r\n\r\n").unwrap() + 4..];
    let sent: Value = serde_json::from_str(body).unwrap();
    assert_eq!(sent["ops"][0]["op"], "set_properties");
    assert_eq!(sent["ops"][0]["set"]["icon_emoji"], "📰");
}
