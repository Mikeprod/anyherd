use super::*;

use anyterm_core::plan::Decision;

use anyterm_core::ObjectId;

impl Review {
    /// Records `decision` for `id` and plans again. A selected object ignores it:
    /// it always moves, and only `unselect_root` removes it.
    pub fn decide(&mut self, id: ObjectId, decision: Decision) -> Result<(), &'static str> {
        if self.request.roots.contains(&id)
            || self.plan.in_bin.contains(&id)
            || self.plan.already_in_target.contains(&id)
        {
            return Ok(());
        }
        if decision == Decision::Reference && !self.may_reference(&id) {
            return Err(NOT_A_MENTION);
        }
        if decision == Decision::Move && !self.may_move(&id) {
            return Err(UNREADABLE_MOVE);
        }
        self.decisions.insert(id, decision);
        self.replan();
        Ok(())
    }
}

impl Review {
    /// Takes the answer back, so the dependency is undecided again and plans again.
    pub fn clear_decision(&mut self, id: &ObjectId) {
        if self.decisions.remove(id).is_some() {
            self.replan();
        }
    }
}

impl Review {
    /// Removes a selected object from the move and plans again. It becomes a
    /// dependency again if another selected object links to it. A move needs
    /// at least one selected object.
    pub fn unselect_root(&mut self, id: &ObjectId) -> Result<(), &'static str> {
        if !self.request.roots.contains(id) {
            return Ok(());
        }
        if self.request.roots.len() == 1 {
            return Err("a move needs at least one selected object; esc closes the review");
        }
        self.request.roots.retain(|root| root != id);
        self.replan();
        Ok(())
    }
}

impl Review {
    /// Takes back every answer on a dependency, so each one is undecided again.
    /// The selected objects stay selected.
    pub fn clear_all_decisions(&mut self) {
        if !self.decisions.is_empty() {
            self.decisions.clear();
            self.replan();
        }
    }
}

impl Review {
    /// Records `decision` for every undecided row, then plans again once. A Reference
    /// skips the rows that may not keep one, and a Move skips the rows that cannot be
    /// moved. Returns how many rows were skipped.
    pub fn decide_undecided(&mut self, decision: Decision) -> usize {
        let undecided: Vec<ObjectId> = self.plan.pending.iter().map(|p| p.id.clone()).collect();
        let mut skipped = 0;
        let mut changed = false;
        for id in undecided {
            if decision == Decision::Reference && !self.may_reference(&id) {
                skipped += 1;
                continue;
            }
            if decision == Decision::Move && !self.may_move(&id) {
                skipped += 1;
                continue;
            }
            self.decisions.insert(id, decision);
            changed = true;
        }
        if changed {
            self.replan();
        }
        skipped
    }
}

impl Review {
    /// Whether `id` may keep a Reference. Unknown dependencies may not.
    #[must_use]
    pub fn may_reference(&self, id: &ObjectId) -> bool {
        self.reference_ok.get(id).copied().unwrap_or(false)
    }
}
