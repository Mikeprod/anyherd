use super::*;

use anyherd_core::plan::Node;
use anyherd_core::ObjectSummary;

use crate::bin_flow::tests::fake::Fake;

fn node(id: &str, name: &str, refs: &[&str]) -> Node {
    Node {
        id: ObjectId::new(id),
        space: SpaceId::new("s1"),
        name: name.into(),
        type_key: "task".into(),
        refs: refs.iter().map(|id| ObjectId::new(*id)).collect(),
    }
}

/// `o1` links to `o2`, and `o3` links to `o1`.
fn fake() -> Fake {
    Fake {
        nodes: vec![node("o1", "One", &["o2"]), node("o2", "Two", &[])],
        values: [
            ("done".to_owned(), PropertyValue::Checkbox(true)),
            ("status".to_owned(), PropertyValue::Other("[]".into())),
        ]
        .into(),
        referrers: vec![ObjectSummary {
            id: ObjectId::new("o3"),
            space: SpaceId::new("s1"),
            name: "Three".into(),
            type_key: "task".into(),
            template_for: None,
            template_default: false,
        }],
        type_id: Some("bafytype".into()),
        ..Fake::default()
    }
}

async fn detail_of(fake: &Fake) -> Detail {
    load_detail(fake, &SpaceId::new("s1"), &ObjectId::new("o1"), &[])
        .await
        .expect("the preview loads")
}

#[tokio::test]
async fn the_preview_has_the_ids_of_the_type_and_of_the_linked_objects() {
    let detail = detail_of(&fake()).await;
    assert_eq!(detail.type_id.as_deref(), Some("bafytype"));
    assert_eq!(detail.property_keys, ["done", "status"]);
    assert_eq!(detail.links[0].id, ObjectId::new("o2"));
    assert_eq!(detail.backlinks[0].id, ObjectId::new("o3"));
}

#[tokio::test]
async fn a_type_that_cannot_be_read_does_not_stop_the_preview() {
    let fake = Fake {
        type_id: None,
        ..fake()
    };
    let detail = detail_of(&fake).await;
    assert_eq!(detail.type_id, None);
    assert_eq!(detail.links[0].name, "Two");
}
