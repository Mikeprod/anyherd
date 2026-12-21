use super::{Node, Via};

use std::collections::{BTreeMap, BTreeSet};

use crate::ObjectId;

/// Objects read so far, by id, and which of them are in the Bin (archived).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Graph {
    nodes: BTreeMap<ObjectId, Node>,
    archived: BTreeSet<ObjectId>,
    /// Per object, per target, the ways the object links to it. Each target is
    /// also in the node's `refs`.
    links: BTreeMap<ObjectId, BTreeMap<ObjectId, BTreeSet<Via>>>,
}

impl Graph {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, node: Node) {
        self.nodes.insert(node.id.clone(), node);
    }

    /// Records how `id` links to each target. Replaces what was recorded before.
    pub fn set_links(&mut self, id: ObjectId, links: impl IntoIterator<Item = (ObjectId, Via)>) {
        let mut by_target: BTreeMap<ObjectId, BTreeSet<Via>> = BTreeMap::new();
        for (target, via) in links {
            by_target.entry(target).or_default().insert(via);
        }
        self.links.insert(id, by_target);
    }

    /// The ways `from` links to `to`. Empty when none were recorded.
    #[must_use]
    pub fn vias(&self, from: &ObjectId, to: &ObjectId) -> BTreeSet<Via> {
        self.links
            .get(from)
            .and_then(|targets| targets.get(to))
            .cloned()
            .unwrap_or_default()
    }

    /// Every node read so far, in id order.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    #[must_use]
    pub fn get(&self, id: &ObjectId) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// Marks an object as in the Bin. A Bin object is never moved: a link to it is
    /// dropped, and the user is not asked (`docs/OPEN-QUESTIONS.md`, question 3).
    pub fn mark_archived(&mut self, id: ObjectId) {
        self.archived.insert(id);
    }

    #[must_use]
    pub fn is_archived(&self, id: &ObjectId) -> bool {
        self.archived.contains(id)
    }
}
