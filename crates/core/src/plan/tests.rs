use super::*;

use std::collections::BTreeMap;

use crate::{ObjectId, SpaceId};

mod decision_tests;
mod dependency_tests;
mod policy_tests;

fn oid(s: &str) -> ObjectId {
    ObjectId::new(s)
}

fn sid(s: &str) -> SpaceId {
    SpaceId::new(s)
}

fn node(id: &str, space: &str, refs: &[&str]) -> Node {
    Node {
        id: oid(id),
        space: sid(space),
        name: id.to_string(),
        type_key: "note".to_string(),
        refs: refs.iter().map(|r| oid(r)).collect(),
    }
}

fn graph(nodes: Vec<Node>) -> Graph {
    let mut g = Graph::new();
    for n in nodes {
        g.insert(n);
    }
    g
}

fn request(roots: &[&str]) -> Request {
    Request {
        roots: roots.iter().map(|r| oid(r)).collect(),
        target: sid("target"),
    }
}

fn decisions(pairs: &[(&str, Decision)]) -> Decisions {
    pairs.iter().map(|(id, d)| (oid(id), *d)).collect()
}

fn run(g: &Graph, r: &Request, d: &Decisions, p: MissingPolicy) -> Plan {
    plan(g, r, d, p).expect("plan should succeed")
}

fn ids(list: &[ObjectId]) -> Vec<&str> {
    list.iter().map(|i| i.as_str()).collect()
}

#[test]
fn an_identical_template_is_reused_and_not_asked_about() {
    let g = graph(vec![node("a", "src", &["t"]), node("t", "src", &[])]);
    let reuse = BTreeMap::from([(oid("t"), oid("twin"))]);
    let plan = plan_with_reuse(
        &g,
        &request(&["a"]),
        &Decisions::new(),
        MissingPolicy::Ask,
        &reuse,
    )
    .unwrap();
    assert_eq!(plan.to_move, vec![oid("a"), oid("t")]);
    assert_eq!(plan.reused, BTreeMap::from([(oid("t"), oid("twin"))]));
    assert!(plan.pending.is_empty(), "{:?}", plan.pending);
    assert_eq!(plan.copy_count(), 1);
}
