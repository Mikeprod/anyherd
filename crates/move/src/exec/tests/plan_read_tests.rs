//! The planner's reads of link targets, against the executor's fake source. A
//! target no space can read is decided by the same rules as the TUI setup.

use super::*;

use anyherd_core::mention;

use anyherd_core::plan::{Node, Plan};

use anyherd_core::SpaceId;

use crate::exec::ExecError;

use crate::input::build_plan;

/// A source root `a` whose text is `body`.
fn root_with_body(fake: &Fake, body: &str) {
    let mut state = fake.state.lock().unwrap();
    state.nodes.insert(
        id("a"),
        Node {
            id: id("a"),
            space: SpaceId::new("src"),
            name: "a".into(),
            type_key: "task".into(),
            refs: Vec::new(),
        },
    );
    state.bodies.insert(id("a"), body.to_owned());
}

async fn plan_of(fake: &Fake) -> Result<Plan, ExecError> {
    build_plan(fake, &SpaceId::new("src"), &SpaceId::new("tgt"), &[id("a")])
        .await
        .map(|(plan, _)| plan)
}

#[tokio::test]
async fn a_mention_to_an_object_deleted_for_good_is_dropped_and_the_plan_is_made() {
    let fake = Fake::default();
    root_with_body(&fake, &format!("See {}.", mention::markup(&id("b"), "B")));
    fake.state.lock().unwrap().gone.insert(id("b"));
    let plan = plan_of(&fake).await.expect("the plan is made");
    assert_eq!(plan.to_move, vec![id("a")]);
    assert!(plan.dropped.contains(&id("b")));
    assert!(plan.references.is_empty());
}

#[tokio::test]
async fn a_body_link_no_space_can_read_is_dropped_not_refused() {
    let fake = Fake::default();
    root_with_body(&fake, "See the note.");
    {
        let mut state = fake.state.lock().unwrap();
        state.links.insert(id("a"), vec![id("c")]);
        state.absent.insert(id("c"));
    }
    let plan = plan_of(&fake).await.expect("the plan is made");
    assert!(plan.dropped.contains(&id("c")));
    assert!(plan.references.is_empty());
}

#[tokio::test]
async fn a_mention_no_space_answers_for_stays_a_reference() {
    let fake = Fake::default();
    root_with_body(&fake, &format!("See {}.", mention::markup(&id("b"), "B")));
    fake.state.lock().unwrap().absent.insert(id("b"));
    let plan = plan_of(&fake).await.expect("the plan is made");
    assert!(plan.references.contains(&id("b")));
    assert!(!plan.dropped.contains(&id("b")));
}

#[tokio::test]
async fn a_property_link_to_an_object_deleted_for_good_still_refuses_the_plan() {
    let fake = Fake::default();
    root_with_body(&fake, "See the note.");
    {
        let mut state = fake.state.lock().unwrap();
        state
            .refs
            .insert((id("a"), "linked_projects".to_owned()), vec![id("e")]);
        state.gone.insert(id("e"));
    }
    assert!(plan_of(&fake).await.is_err());
}
