use super::{Decision, Decisions, Graph, MissingPolicy, Pending, Plan, PlanError, Request, Via};

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::{ObjectId, SpaceId};

/// State of one planning pass.
pub(super) struct Walk<'a> {
    pub(super) graph: &'a Graph,
    pub(super) decisions: &'a Decisions,
    pub(super) reuse: &'a BTreeMap<ObjectId, ObjectId>,
    pub(super) policy: MissingPolicy,
    pub(super) roots: Vec<ObjectId>,
    pub(super) target: SpaceId,
    pub(super) source: SpaceId,
    pub(super) visited: BTreeSet<ObjectId>,
    pub(super) queue: VecDeque<ObjectId>,
    pub(super) listed: BTreeSet<ObjectId>,
    /// Targets that a moved object links to other than by a mention.
    pub(super) plain: BTreeSet<ObjectId>,
    /// Every way a moved object links to each target.
    pub(super) via: BTreeMap<ObjectId, BTreeSet<Via>>,
    pub(super) plan: Plan,
}

impl<'a> Walk<'a> {
    pub(super) fn new(
        graph: &'a Graph,
        request: &Request,
        decisions: &'a Decisions,
        policy: MissingPolicy,
        source: SpaceId,
        reuse: &'a BTreeMap<ObjectId, ObjectId>,
    ) -> Self {
        let plan = Plan {
            source: source.clone(),
            target: request.target.clone(),
            to_move: Vec::new(),
            reused: BTreeMap::new(),
            already_in_target: Vec::new(),
            references: Vec::new(),
            dropped: Vec::new(),
            in_bin: Vec::new(),
            pending: Vec::new(),
            needs_fetch: Vec::new(),
        };
        Self {
            graph,
            decisions,
            reuse,
            policy,
            roots: request.roots.clone(),
            target: request.target.clone(),
            source,
            visited: BTreeSet::new(),
            queue: VecDeque::new(),
            listed: BTreeSet::new(),
            plain: BTreeSet::new(),
            via: BTreeMap::new(),
            plan,
        }
    }

    pub(super) fn run(&mut self) {
        for root in self.roots.clone() {
            self.visit_root(root);
        }
        while let Some(id) = self.queue.pop_front() {
            self.visit_refs_of(&id);
        }
    }

    pub(super) fn visit_root(&mut self, root: ObjectId) {
        let in_target = self
            .graph
            .get(&root)
            .is_some_and(|node| node.space == self.target);
        if in_target {
            push_unique(&mut self.listed, &mut self.plan.already_in_target, root);
        } else if self.graph.is_archived(&root) {
            // A selected Bin object is left out like a Bin dependency: never moved.
            if !self.plan.dropped.contains(&root) {
                self.plan.dropped.push(root.clone());
            }
            push_unique(&mut self.listed, &mut self.plan.in_bin, root);
        } else {
            self.enqueue(root);
        }
    }

    pub(super) fn visit_refs_of(&mut self, id: &ObjectId) {
        let refs = match self.graph.get(id) {
            Some(node) => node.refs.clone(),
            None => return,
        };
        for reference in refs {
            let vias = self.graph.vias(id, &reference);
            // A link with no recorded kind, or a property link, is plain. A mention or
            // a body link can keep a Reference (DESIGN.md section 7, step 2).
            if vias.is_empty()
                || vias
                    .iter()
                    .any(|via| !matches!(via, Via::Mention | Via::BodyLink))
            {
                self.plain.insert(reference.clone());
            }
            self.via.entry(reference.clone()).or_default().extend(vias);
            self.visit_ref(reference, id);
        }
    }

    pub(super) fn visit_ref(&mut self, reference: ObjectId, from: &ObjectId) {
        if self.visited.contains(&reference) {
            return;
        }
        let Some(dep) = self.graph.get(&reference) else {
            self.visit_unknown(reference);
            return;
        };
        if dep.space == self.target {
            push_unique(
                &mut self.listed,
                &mut self.plan.already_in_target,
                reference,
            );
            return;
        }
        if self.graph.is_archived(&reference) {
            if !self.plan.dropped.contains(&reference) {
                self.plan.dropped.push(reference.clone());
            }
            push_unique(&mut self.listed, &mut self.plan.in_bin, reference);
            return;
        }
        if let Some(twin) = self.reuse.get(&reference).cloned() {
            self.plan.reused.insert(reference.clone(), twin);
            self.enqueue(reference);
            return;
        }
        match self.decision_for(&reference) {
            Some(Decision::Move) => self.enqueue(reference),
            Some(Decision::Reference) => {
                push_unique(&mut self.listed, &mut self.plan.references, reference);
            }
            Some(Decision::Drop) => {
                push_unique(&mut self.listed, &mut self.plan.dropped, reference);
            }
            None => self.add_pending(reference, from),
        }
    }

    /// A reference the graph does not hold. Decided Reference or Drop, it needs no
    /// read; otherwise it must be read before the plan can decide it.
    pub(super) fn visit_unknown(&mut self, reference: ObjectId) {
        match self.decisions.get(&reference) {
            Some(Decision::Reference) => {
                push_unique(&mut self.listed, &mut self.plan.references, reference);
            }
            Some(Decision::Drop) => {
                push_unique(&mut self.listed, &mut self.plan.dropped, reference);
            }
            _ => push_unique(&mut self.listed, &mut self.plan.needs_fetch, reference),
        }
    }

    /// The explicit decision, else the policy. `None` means the user must decide.
    pub(super) fn decision_for(&self, id: &ObjectId) -> Option<Decision> {
        if let Some(decision) = self.decisions.get(id) {
            return Some(*decision);
        }
        match self.policy {
            MissingPolicy::Ask => None,
            MissingPolicy::Move => Some(Decision::Move),
            MissingPolicy::Reference => Some(Decision::Reference),
            MissingPolicy::Drop => Some(Decision::Drop),
        }
    }

    pub(super) fn add_pending(&mut self, id: ObjectId, from: &ObjectId) {
        if self.listed.contains(&id) {
            return;
        }
        let Some(dep) = self.graph.get(&id) else {
            return;
        };
        let in_source = dep.space == self.source;
        let suggested = (dep.type_key != "template").then_some(Decision::Move);
        self.listed.insert(id.clone());
        self.plan.pending.push(Pending {
            id,
            space: dep.space.clone(),
            name: dep.name.clone(),
            type_key: dep.type_key.clone(),
            referenced_by: from.clone(),
            in_source,
            suggested,
            via: Vec::new(),
            reference_allowed: false,
        });
    }

    pub(super) fn enqueue(&mut self, id: ObjectId) {
        if self.visited.insert(id.clone()) {
            self.plan.to_move.push(id.clone());
            self.queue.push_back(id);
        }
    }

    pub(super) fn finish(self) -> Plan {
        let mut plan = self.plan;
        for pending in &mut plan.pending {
            pending.reference_allowed = !self.plain.contains(&pending.id);
            pending.via = self
                .via
                .get(&pending.id)
                .map(|vias| vias.iter().cloned().collect())
                .unwrap_or_default();
        }
        plan
    }
}

/// The space the moving roots come from. Roots already in the target do not
/// count. Fails when nothing is selected, or when every root is in the target.
pub(super) fn source_space(
    graph: &Graph,
    roots: &[ObjectId],
    target: &SpaceId,
) -> Result<SpaceId, PlanError> {
    if roots.is_empty() {
        return Err(PlanError::NoRoots);
    }
    let mut source: Option<SpaceId> = None;
    for id in roots {
        let node = graph
            .get(id)
            .ok_or_else(|| PlanError::UnknownRoot(id.clone()))?;
        if node.space == *target {
            continue;
        }
        match &source {
            None => source = Some(node.space.clone()),
            Some(space) if *space != node.space => return Err(PlanError::MixedSpaces),
            Some(_) => {}
        }
    }
    source.ok_or(PlanError::SameSpace)
}

pub(super) fn push_unique(seen: &mut BTreeSet<ObjectId>, list: &mut Vec<ObjectId>, id: ObjectId) {
    if seen.insert(id.clone()) {
        list.push(id);
    }
}
