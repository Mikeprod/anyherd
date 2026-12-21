//! Dependencies the plan needs read after an answer. An answer can reveal objects
//! that were behind an undecided dependency, so the caller reads them in the source
//! space and hands the replies back here.

use super::*;

use anyterm_core::plan::{Node, Via};

impl Review {
    /// The space the move reads from: the space of the selected objects.
    #[must_use]
    pub fn source(&self) -> Option<SpaceId> {
        self.request
            .roots
            .first()
            .and_then(|id| self.graph.get(id))
            .map(|node| node.space.clone())
    }

    /// The dependencies the plan needs read that no read has been asked for. Each is
    /// returned once: it stays in flight until `add_fetched` or `fetch_failed`.
    pub fn ids_to_fetch(&mut self) -> Vec<ObjectId> {
        let ids: Vec<ObjectId> = self
            .plan
            .needs_fetch
            .iter()
            .filter(|id| !self.fetching.contains(*id))
            .cloned()
            .collect();
        self.fetching.extend(ids.iter().cloned());
        ids
    }

    /// A read failed: nothing is in flight, so the next answer asks again.
    pub fn fetch_failed(&mut self) {
        self.fetching.clear();
    }

    /// Adds what a read of the source space returned, then plans again. An object the
    /// source cannot answer is left undecided and unreadable, so the user chooses for it.
    pub fn add_fetched(
        &mut self,
        nodes: Vec<Node>,
        archived: Vec<ObjectId>,
        links: Vec<(ObjectId, Vec<(ObjectId, Via)>)>,
        missing: Vec<ObjectId>,
        gone: Vec<ObjectId>,
    ) {
        let space = self.source().unwrap_or_else(|| self.request.target.clone());
        for node in nodes {
            self.fetching.remove(&node.id);
            self.graph.insert(node);
        }
        for id in archived {
            self.graph.mark_archived(id);
        }
        for (id, targets) in links {
            self.graph.set_links(id, targets);
        }
        for id in missing.into_iter().chain(gone) {
            self.fetching.remove(&id);
            self.graph.insert(Node {
                id: id.clone(),
                space: space.clone(),
                name: String::new(),
                type_key: String::new(),
                refs: Vec::new(),
            });
            self.unreadable.insert(id);
        }
        self.replan();
    }
}
