use super::*;

use reqwest::header::AUTHORIZATION;

use crate::auth::ApiKey;

use crate::http::transport::{status_message, VERSION_HEADER};

#[test]
pub(super) fn base_url_must_be_http() {
    assert_eq!(
        normalise_base_url("http://127.0.0.1:31009/").unwrap(),
        "http://127.0.0.1:31009"
    );
    assert!(normalise_base_url("127.0.0.1:31009").is_err());
    assert!(normalise_base_url("ftp://x").is_err());
}

#[test]
pub(super) fn paged_path_adds_query_once() {
    assert_eq!(
        paged_path("/v2/spaces", 0, 100),
        "/v2/spaces?offset=0&limit=100"
    );
    assert_eq!(
        paged_path("/v2/spaces/s/objects?include=properties", 200, 100),
        "/v2/spaces/s/objects?include=properties&offset=200&limit=100"
    );
}

#[test]
pub(super) fn status_message_keeps_the_server_text() {
    let body = br#"{"object":"error","status":500,"message":"failed to create a new challenge"}"#;
    assert_eq!(
        status_message(500, body),
        "server error (failed to create a new challenge)"
    );
    assert_eq!(status_message(500, b"not json"), "server error");
}

#[test]
pub(super) fn default_headers_carry_key_and_version() {
    let key = ApiKey::new("abc123").unwrap();
    let headers = default_headers("2025-11-08", &key).unwrap();
    assert_eq!(headers[AUTHORIZATION], "Bearer abc123");
    assert!(headers[AUTHORIZATION].is_sensitive());
    assert_eq!(headers[VERSION_HEADER], "2025-11-08");
}

#[tokio::test]
pub(super) async fn spaces_follow_has_more_across_pages() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"data":[{"id":"s1","name":"Work"}],"has_more":true}"#,
                ),
                (
                    200,
                    r#"{"data":[{"id":"s2","name":"Personal"}],"has_more":false}"#,
                ),
            ],
        )
    });

    let spaces = backend_for(&base).spaces().await.unwrap();
    let requests = server.join().unwrap();

    let names: Vec<&str> = spaces.iter().map(|space| space.name.as_str()).collect();
    assert_eq!(names, ["Work", "Personal"]);
    assert!(requests[0].starts_with("GET /v2/spaces?offset=0&limit=100 HTTP/1.1"));
    // The second page starts after the one row received.
    assert!(requests[1].starts_with("GET /v2/spaces?offset=1&limit=100 HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn every_request_carries_the_key_and_the_version() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(200, r#"{"data":[],"has_more":false}"#)])
    });

    backend_for(&base).spaces().await.unwrap();
    let requests = server.join().unwrap();

    let lower = requests[0].to_ascii_lowercase();
    assert!(lower.contains("authorization: bearer test-key"));
    assert!(lower.contains("anytype-version: 2025-11-08"));
}

#[tokio::test]
pub(super) async fn server_error_keeps_the_server_message() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                500,
                r#"{"object":"error","status":500,"message":"failed to create a new challenge"}"#,
            )],
        )
    });

    let error = backend_for(&base).spaces().await.unwrap_err();
    server.join().unwrap();

    assert!(error.is_server_error());
    assert!(error
        .to_string()
        .contains("failed to create a new challenge"));
}

#[test]
pub(super) fn url_joins_base_and_path() {
    let key = ApiKey::new("k").unwrap();
    let backend = HttpBackend::new("http://127.0.0.1:31009/", "2025-11-08", &key).unwrap();
    assert_eq!(
        backend.url("/v2/spaces"),
        "http://127.0.0.1:31009/v2/spaces"
    );
}
