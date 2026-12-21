use super::*;

use anyterm_core::schema::{PropertyDef, SchemaStep};

use anyterm_core::SpaceId;

pub use auth::ApiKey;

pub use http::HttpBackend;

fn backend_for(base: &str) -> HttpBackend {
    HttpBackend::new(base, "2025-11-08", &ApiKey::new("test-key").unwrap()).unwrap()
}

fn two_steps() -> Vec<SchemaStep> {
    vec![
        SchemaStep::CreateProperty {
            key: "due".into(),
            format: "date".into(),
        },
        SchemaStep::CreateType {
            key: "task".into(),
            name: "Task".into(),
            properties: vec![
                PropertyDef::new("done", "checkbox"),
                PropertyDef::new("due", "date"),
            ],
            plural_name: None,
        },
    ]
}

#[tokio::test]
async fn steps_run_in_order_property_before_type() {
    let (listener, base) = test_server::bind();
    let server = std::thread::spawn(move || {
        test_server::serve(
            listener,
            vec![
                (201, r#"{"id":"p","key":"due"}"#),
                (201, r#"{"id":"t","key":"task"}"#),
            ],
        )
    });

    apply_schema_steps(&backend_for(&base), &SpaceId::new("s1"), &two_steps())
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert!(requests[0].starts_with("POST /v2/spaces/s1/properties "));
    assert!(requests[1].starts_with("POST /v2/spaces/s1/types "));
}

#[tokio::test]
async fn the_first_failure_stops_the_steps() {
    let (listener, base) = test_server::bind();
    let server = std::thread::spawn(move || {
        test_server::serve(listener, vec![(400, r#"{"code":"validation_failed"}"#)])
    });

    let result = apply_schema_steps(&backend_for(&base), &SpaceId::new("s1"), &two_steps()).await;
    let requests = server.join().unwrap();

    assert!(result.is_err());
    assert_eq!(
        requests.len(),
        1,
        "the type must not be created after a failed property"
    );
}

#[tokio::test]
async fn plan_type_creation_reads_both_sides_and_plans_the_missing_property() {
    let (listener, base) = test_server::bind();
    let server = std::thread::spawn(move || {
        test_server::serve(
            listener,
            vec![
                (
                    200,
                    r#"{"data":[{"key":"task","name":"Task"}],"has_more":false}"#,
                ),
                (
                    200,
                    r#"{"type_settings":{"property_definitions":[{"property":"done","format":"checkbox"},{"property":"due","format":"date"}]}}"#,
                ),
                (200, r#"{"type_settings":{"plural_name":"Tasks"}}"#),
                (200, r#"{"data":[],"has_more":false}"#),
                (
                    200,
                    r#"{"data":[{"key":"done","name":"Done","format":"checkbox"}],"has_more":false}"#,
                ),
            ],
        )
    });
    let key = ApiKey::new("test-key").unwrap();
    let backend = HttpBackend::new(&base, "2025-11-08", &key).unwrap();

    let steps = plan_type_creation(&backend, &SpaceId::new("src"), &SpaceId::new("dst"), "task")
        .await
        .unwrap();
    let requests = server.join().unwrap();

    assert_eq!(requests.len(), 5);
    assert!(requests[0].contains("/v2/spaces/src/types"));
    assert!(requests[2].contains("/v2/spaces/src/types/task"));
    assert!(requests[4].contains("/v2/spaces/dst/properties"));
    assert_eq!(
        steps,
        Ok(vec![
            SchemaStep::CreateProperty {
                key: "due".into(),
                format: "date".into()
            },
            SchemaStep::CreateType {
                key: "task".into(),
                name: "Task".into(),
                properties: vec![
                    PropertyDef::new("done", "checkbox"),
                    PropertyDef::new("due", "date")
                ],
                plural_name: Some("Tasks".into()),
            },
        ])
    );
}
