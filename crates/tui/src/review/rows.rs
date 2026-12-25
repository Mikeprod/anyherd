use super::*;

use anyherd_core::plan::Decision;

use anyherd_core::ObjectId;

impl Review {
    #[must_use]
    pub fn rows(&self) -> Vec<Row> {
        let mut rows: Vec<Row> = self
            .request
            .roots
            .iter()
            .filter_map(|id| self.root_row(id))
            .collect();
        rows.extend(self.plan.pending.iter().map(|pending| Row {
            id: pending.id.clone(),
            space: pending.space.clone(),
            name: pending.name.clone(),
            type_key: pending.type_key.clone(),
            decision: None,
            // An unreadable object cannot be moved, so Move is not suggested for it.
            suggested: pending.suggested.filter(|_| self.may_move(&pending.id)),
            root: false,
            may_reference: pending.reference_allowed,
            may_move: self.may_move(&pending.id),
            in_target: false,
            via: pending.via.clone(),
            linked_from: self.linked_from(&pending.id),
        }));
        let moved: Vec<&ObjectId> = self
            .plan
            .to_move
            .iter()
            .filter(|id| !self.request.roots.contains(id) && !self.plan.reused.contains_key(id))
            .collect();
        let decided = [
            (moved, Decision::Move),
            (self.plan.references.iter().collect(), Decision::Reference),
            (
                self.plan
                    .dropped
                    .iter()
                    .filter(|id| !self.plan.in_bin.contains(id))
                    .collect(),
                Decision::Drop,
            ),
        ];
        for (ids, decision) in decided {
            rows.extend(
                ids.into_iter()
                    .filter_map(|id| self.decided_row(id, decision)),
            );
        }
        // Objects already in the target stay where they are: shown, not answered.
        rows.extend(
            self.plan
                .already_in_target
                .iter()
                .filter_map(|id| self.in_target_row(id)),
        );
        // Objects in the Bin are dropped, and the answer cannot change.
        rows.extend(
            self.plan
                .in_bin
                .iter()
                .filter_map(|id| self.decided_row(id, Decision::Drop)),
        );
        rows
    }
}

impl Review {
    pub(super) fn root_row(&self, id: &ObjectId) -> Option<Row> {
        let node = self.graph.get(id)?;
        Some(Row {
            id: id.clone(),
            space: node.space.clone(),
            name: node.name.clone(),
            type_key: node.type_key.clone(),
            decision: Some(Decision::Move),
            suggested: Some(Decision::Move),
            root: true,
            may_reference: false,
            may_move: true,
            in_target: false,
            via: Vec::new(),
            linked_from: None,
        })
    }
}

impl Review {
    pub(super) fn decided_row(&self, id: &ObjectId, decision: Decision) -> Option<Row> {
        let node = self.graph.get(id)?;
        Some(Row {
            id: id.clone(),
            space: node.space.clone(),
            name: node.name.clone(),
            type_key: node.type_key.clone(),
            decision: Some(decision),
            // The planner suggests Move, except for templates (open question 12, GitHub issue #168).
            // An unreadable object cannot be moved, so Move is not suggested for it.
            suggested: (node.type_key != "template" && self.may_move(id)).then_some(Decision::Move),
            root: false,
            may_reference: self.may_reference(id),
            may_move: self.may_move(id),
            in_target: false,
            via: self.vias.get(id).cloned().unwrap_or_default(),
            linked_from: self.linked_from(id),
        })
    }
}

impl Review {
    pub(super) fn in_target_row(&self, id: &ObjectId) -> Option<Row> {
        let node = self.graph.get(id)?;
        Some(Row {
            id: id.clone(),
            space: node.space.clone(),
            name: node.name.clone(),
            type_key: node.type_key.clone(),
            decision: None,
            suggested: None,
            root: false,
            may_reference: false,
            may_move: false,
            in_target: true,
            via: self.vias.get(id).cloned().unwrap_or_default(),
            linked_from: self.linked_from(id),
        })
    }
}

impl Review {
    #[must_use]
    pub fn cursor(&self) -> usize {
        self.cursor
    }
}

impl Review {
    #[must_use]
    pub fn highlighted(&self) -> Option<Row> {
        self.rows().into_iter().nth(self.cursor)
    }
}

impl Review {
    pub fn move_cursor(&mut self, delta: isize) {
        let last = self.rows().len().saturating_sub(1);
        let next = self.cursor.saturating_add_signed(delta);
        self.cursor = next.min(last);
    }
}

impl Review {
    /// The name of the object that first links to `id`, or its id when it has no name.
    pub(super) fn linked_from(&self, id: &ObjectId) -> Option<String> {
        let referrer = self.referenced_by.get(id)?;
        let name = self
            .graph
            .get(referrer)
            .map(|node| node.name.clone())
            .filter(|name| !name.is_empty());
        Some(name.unwrap_or_else(|| referrer.to_string()))
    }
}
