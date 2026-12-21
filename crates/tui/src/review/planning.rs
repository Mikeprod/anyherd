use super::*;

use anyterm_core::plan::{
    plan_with_reuse, Decisions, Graph, MissingPolicy, Node, Plan, PlanError, Request,
};

use std::collections::{BTreeMap, BTreeSet};

use anyterm_core::ObjectId;

impl Review {
    /// Plans the request once with no decisions. Fails when the request is invalid.
    pub fn open(graph: Graph, request: Request, policy: MissingPolicy) -> Result<Self, PlanError> {
        Self::open_with(graph, request, policy, Decisions::new())
    }

    /// Plans the request with decisions already made, such as a Reference the
    /// setup gave a mention the source cannot answer. Fails when the request is invalid.
    pub fn open_with(
        graph: Graph,
        request: Request,
        policy: MissingPolicy,
        decisions: Decisions,
    ) -> Result<Self, PlanError> {
        Self::open_with_reuse(graph, request, policy, decisions, BTreeMap::new())
    }

    /// Plans the request as `open_with`, where `reuse` maps each dependency template
    /// the target already has identical to that target template (`Plan::reused`).
    pub fn open_with_reuse(
        graph: Graph,
        request: Request,
        policy: MissingPolicy,
        decisions: Decisions,
        reuse: BTreeMap<ObjectId, ObjectId>,
    ) -> Result<Self, PlanError> {
        let plan = plan_with_reuse(&graph, &request, &decisions, policy, &reuse)?;
        let mut review = Self {
            request,
            graph,
            decisions,
            policy,
            plan,
            cursor: 0,
            reference_ok: BTreeMap::new(),
            vias: BTreeMap::new(),
            unreadable: BTreeSet::new(),
            reuse,
            fetching: BTreeSet::new(),
            referenced_by: BTreeMap::new(),
        };
        review.remember_pending();
        // Start on the first object the user still has to decide, past the selected ones.
        review.cursor = review.rows().iter().position(|row| !row.root).unwrap_or(0);
        Ok(review)
    }

    /// Marks the dependencies the source space could not answer. They may not be moved.
    #[must_use]
    pub fn with_unreadable(mut self, ids: BTreeSet<ObjectId>) -> Self {
        self.unreadable = ids;
        self
    }

    /// Whether Move may be chosen for `id`: an unreadable object cannot be copied.
    #[must_use]
    pub fn may_move(&self, id: &ObjectId) -> bool {
        !self.unreadable.contains(id)
    }
}

impl Review {
    #[must_use]
    pub fn plan(&self) -> &Plan {
        &self.plan
    }
}

impl Review {
    #[must_use]
    pub fn request(&self) -> &Request {
        &self.request
    }
}

impl Review {
    #[must_use]
    pub fn counts(&self) -> Counts {
        Counts {
            to_move: self.plan.copy_count(),
            already_in_target: self.plan.already_in_target.len(),
            references: self.plan.references.len(),
            dropped: self
                .plan
                .dropped
                .iter()
                .filter(|id| !self.plan.in_bin.contains(id))
                .count(),
            in_bin: self.plan.in_bin.len(),
            pending: self.plan.pending.len(),
            needs_fetch: self.plan.needs_fetch.len(),
        }
    }
}

impl Review {
    /// The selected objects, then the undecided dependencies, then the dependencies
    /// answered Move, Reference and Drop.
    /// The references a moved object makes to an object in the Bin, as (moved
    /// object, Bin object, how). A mention is written as plain text in the copy;
    /// a link is not kept.
    #[must_use]
    pub fn bin_references(&self) -> Vec<(ObjectId, ObjectId, anyterm_core::plan::Via)> {
        let mut found = Vec::new();
        for from in &self.plan.to_move {
            for to in &self.plan.in_bin {
                for via in self.graph.vias(from, to) {
                    found.push((from.clone(), to.clone(), via));
                }
            }
        }
        found
    }
}

impl Review {
    /// The type keys of the objects that would move, each once, in plan order.
    #[must_use]
    pub fn moved_type_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = Vec::new();
        for node in self.plan.to_move.iter().filter_map(|id| self.graph.get(id)) {
            if !keys.contains(&node.type_key) {
                keys.push(node.type_key.clone());
            }
        }
        keys
    }
}

impl Review {
    /// Adds an object that was fetched after `needs_fetch` reported it, then plans again.
    pub fn add_node(&mut self, node: Node) {
        self.graph.insert(node);
        self.replan();
    }
}

impl Review {
    pub(super) fn replan(&mut self) {
        // `open` validated the request and the roots stay in the graph, so this cannot fail.
        let reuse = &self.reuse;
        if let Ok(plan) = plan_with_reuse(
            &self.graph,
            &self.request,
            &self.decisions,
            self.policy,
            reuse,
        ) {
            self.plan = plan;
        }
        self.remember_pending();
        let last = self.rows().len().saturating_sub(1);
        self.cursor = self.cursor.min(last);
    }
}

impl Review {
    pub(super) fn remember_pending(&mut self) {
        for pending in &self.plan.pending {
            self.reference_ok
                .insert(pending.id.clone(), pending.reference_allowed);
            self.vias.insert(pending.id.clone(), pending.via.clone());
            self.referenced_by
                .insert(pending.id.clone(), pending.referenced_by.clone());
        }
    }
}
