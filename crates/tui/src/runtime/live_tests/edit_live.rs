use super::*;

use anyterm_core::SpaceId;

use anyterm_backend::{ApiKey, HttpBackend};

#[tokio::test]
#[ignore = "writes to ANYTERM_TEST_SPACE; needs a running Anytype"]
pub(super) async fn e_and_g_write_through_the_app_state_machine() {
    if super::helpers::skip_unless_set(&["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]) {
        return;
    }
    let [space, key] = require_env(["ANYTERM_TEST_SPACE", "ANYTERM_API_KEY"]);
    let url = std::env::var("ANYTERM_URL").unwrap_or_else(|_| "http://127.0.0.1:31009".into());
    let client = reqwest::Client::new();
    let backend = HttpBackend::new(&url, VERSION, &ApiKey::new(key.clone()).unwrap()).unwrap();
    let space_id = SpaceId::new(space.clone());

    let a = create_probe(&client, &url, &space, &key, "tui m3 probe A").await;
    let b = create_probe(&client, &url, &space, &key, "tui m3 probe B").await;
    println!("probes: {a} and {b}");
    let result = scenario(&backend, &space_id).await;
    for id in [&a, &b] {
        delete_probe(&client, &url, &space, &key, id).await;
    }
    println!("deleted probes");
    result.unwrap();
}
