use anyherd_core::access::Permission;
use anyherd_core::SpaceId;

use super::backend_for;

fn served(responses: Vec<(u16, &'static str)>) -> (String, std::thread::JoinHandle<Vec<String>>) {
    let (listener, base) = crate::test_server::bind();
    let server = std::thread::spawn(move || crate::test_server::serve(listener, responses));
    (base, server)
}

#[tokio::test]
async fn whoami_gives_the_permission_of_each_space() {
    let (base, server) = served(vec![(
        200,
        r#"{"grant":{"scoped":true,"restricted":true,"all_spaces":false,"permission":"readwrite",
            "spaces":[{"id":"s1","name":"Work","permission":"readwrite"},
                      {"id":"s2","name":"Shared","permission":"read"}]}}"#,
    )]);
    let access = backend_for(&base).key_access().await.unwrap();
    let requests = server.join().unwrap();
    assert!(requests[0].starts_with("GET /v2/auth/whoami?spaces=true HTTP/1.1"));
    assert_eq!(access.of(&SpaceId::new("s1")), Permission::ReadWrite);
    assert_eq!(access.of(&SpaceId::new("s2")), Permission::Read);
    assert_eq!(access.of(&SpaceId::new("s3")), Permission::Unknown);
}

#[tokio::test]
async fn a_key_without_a_grant_is_unknown() {
    let (base, server) = served(vec![(200, r#"{"key_status":"legacy"}"#)]);
    let access = backend_for(&base).key_access().await.unwrap();
    server.join().unwrap();
    assert_eq!(access.of(&SpaceId::new("s1")), Permission::Unknown);
}

#[tokio::test]
async fn a_shared_space_gives_the_own_role() {
    let (base, server) = served(vec![
        (200, r#"{"data":[{"id":"m1"}],"total":3,"has_more":true}"#),
        (200, r#"{"id":"m2","role":"owner"}"#),
    ]);
    // Unwrapped before the join: a failed request would leave the server waiting.
    let role = backend_for(&base)
        .shared_role(&SpaceId::new("s1"))
        .await
        .unwrap();
    let requests = server.join().unwrap();
    assert_eq!(role.as_deref(), Some("owner"));
    assert!(requests[0].starts_with("GET /v2/spaces/s1/members?limit=1 HTTP/1.1"));
    assert!(requests[1].starts_with("GET /v2/spaces/s1/members/me HTTP/1.1"));
}

#[tokio::test]
async fn a_space_with_one_member_has_no_shared_role() {
    let (base, server) = served(vec![(
        200,
        r#"{"data":[{"id":"m1","role":"owner"}],"total":1,"has_more":false}"#,
    )]);
    // Unwrapped before the join: a failed request would leave the server waiting.
    let role = backend_for(&base)
        .shared_role(&SpaceId::new("s1"))
        .await
        .unwrap();
    server.join().unwrap();
    assert_eq!(role, None);
}
