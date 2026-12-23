use super::*;

use std::collections::BTreeMap;

use anyherd_core::plan::Plan;

use anyherd_core::ObjectId;

use crate::exec::Copyable;

use std::sync::Mutex;

use anyherd_backend::BackendError;
use anyherd_core::mention::Mention;
use anyherd_core::SpaceId;

mod copy_tests;
mod fake_backend;
mod verify_tests;

fn id(value: &str) -> ObjectId {
    ObjectId::new(value)
}

fn plan(to_move: &[&str], already: &[&str], dropped: &[&str], references: &[&str]) -> Plan {
    Plan {
        source: SpaceId::new("src"),
        target: SpaceId::new("dst"),
        to_move: to_move.iter().map(|v| id(v)).collect(),
        reused: BTreeMap::new(),
        already_in_target: already.iter().map(|v| id(v)).collect(),
        references: references.iter().map(|v| id(v)).collect(),
        dropped: dropped.iter().map(|v| id(v)).collect(),
        in_bin: Vec::new(),
        pending: Vec::new(),
        needs_fetch: Vec::new(),
    }
}

fn collection(value: &str, name: &str, members: &[&str]) -> Copyable {
    Copyable {
        icon: None,
        id: id(value),
        type_key: "collection".into(),
        name: name.into(),
        markdown: String::new(),
        blocks: Vec::new(),
        scalars: BTreeMap::new(),
        references: BTreeMap::new(),
        body_links: Vec::new(),
        mentions: Vec::<Mention>::new(),
        members: members.iter().map(|v| id(v)).collect(),
        template: None,
    }
}

fn copies(pairs: &[(&str, &str)]) -> BTreeMap<ObjectId, ObjectId> {
    pairs.iter().map(|(old, new)| (id(old), id(new))).collect()
}

fn unused() -> BackendError {
    BackendError::Config("not used by the collection tests".into())
}

/// An in-memory target for collections. Other reads and writes are unused.
#[derive(Default)]
struct Fake {
    state: Mutex<FakeState>,
}

#[derive(Default)]
struct FakeState {
    next: usize,
    /// Every collection, by id, with its name and items in stored order.
    made: BTreeMap<ObjectId, (String, Vec<ObjectId>)>,
}

impl Fake {
    fn seed_collection(&self, value: &str, items: &[&str]) {
        let items = items.iter().map(|v| id(v)).collect();
        self.state
            .lock()
            .unwrap()
            .made
            .insert(id(value), (String::new(), items));
    }

    fn made(&self) -> Vec<(ObjectId, (String, Vec<ObjectId>))> {
        self.state
            .lock()
            .unwrap()
            .made
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}
