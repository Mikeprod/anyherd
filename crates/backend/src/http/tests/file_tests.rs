use super::*;

use anyterm_core::{ObjectId, SpaceId};

#[tokio::test]
pub(super) async fn upload_file_posts_a_multipart_body_with_the_name_and_bytes() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(
            listener,
            vec![(
                201,
                r#"{"id":"f2","name":"a.txt","mime_type":"text/plain","size":5}"#,
            )],
        )
    });

    let id = backend_for(&base)
        .upload_file(&SpaceId::new("s1"), "a.txt", b"hello")
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(id, ObjectId::new("f2"));
    assert!(requests[0].starts_with("POST /v2/spaces/s1/files HTTP/1.1"));
    let lower = requests[0].to_ascii_lowercase();
    assert!(lower.contains("content-type: multipart/form-data; boundary=anyterm-file-boundary"));
    assert!(requests[0].contains(r#"name="file"; filename="a.txt""#));
    assert!(requests[0].ends_with("hello\r\n--anyterm-file-boundary--\r\n"));
}

#[tokio::test]
pub(super) async fn download_file_reads_the_content_route() {
    let (listener, base) = crate::test_server::bind();
    let server =
        std::thread::spawn(move || crate::test_server::serve(listener, vec![(200, "hello")]));

    let bytes = backend_for(&base)
        .download_file(&SpaceId::new("s1"), &ObjectId::new("f1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(bytes, b"hello");
    assert!(requests[0].starts_with("GET /v2/spaces/s1/files/f1/content HTTP/1.1"));
}

#[tokio::test]
pub(super) async fn download_file_maps_a_missing_file_to_not_found() {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || {
        crate::test_server::serve(listener, vec![(404, r#"{"message":"no such file"}"#)])
    });

    let error = backend_for(&base)
        .download_file(&SpaceId::new("s1"), &ObjectId::new("f1"))
        .await
        .unwrap_err();
    server.join().unwrap();

    assert!(error.is_not_found());
}

#[test]
pub(super) fn multipart_file_refuses_data_that_contains_the_boundary() {
    let data = b"x--anyterm-file-boundary--y";
    assert!(multipart_file("a.bin", data).is_err());
}

#[test]
pub(super) fn multipart_file_escapes_the_file_name() {
    let body = multipart_file("say \"hi\"\\.txt", b"ok").unwrap();
    let text = String::from_utf8(body).unwrap();
    assert!(text.contains(r#"filename="say \"hi\"\\.txt""#));
    assert!(text.contains("\r\n\r\nok\r\n--anyterm-file-boundary--\r\n"));
}
