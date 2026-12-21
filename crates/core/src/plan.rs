//! Move planner (DESIGN.md section 7, step 2). Pure: no IO, no backend.
//!
//! The caller holds a `Graph` of the objects it has read so far. `plan` walks
//! the references of the selected roots and sorts each reachable object into
//! one of the plan's lists. Objects the graph does not hold yet come back in
//! `needs_fetch`; the caller reads them and plans again. The user's answers
//! come in as `Decisions`, so a re-plan after "Move" finds the next layer.

use std::collections::BTreeMap;

use crate::ObjectId;
mod graph;
#[cfg(test)]
mod tests;
mod types;
mod walk;

pub use graph::Graph;
pub use types::Decision;
pub use types::Decisions;
pub use types::MissingPolicy;
pub use types::Node;
pub use types::Pending;
pub use types::Plan;
pub use types::PlanError;
pub use types::Request;
pub use types::Via;
use walk::{source_space, Walk};

/// Holds `held` out of a plan. Each one leaves `to_move`, and is dropped from the
/// copies that link to it, since a link cannot reach another space. A held root
/// is taken out of `roots` too. Returns the plan and the roots that remain.
#[must_use]
pub fn hold_out(plan: &Plan, roots: &[ObjectId], held: &[ObjectId]) -> (Plan, Vec<ObjectId>) {
    let mut out = plan.clone();
    out.to_move.retain(|id| !held.contains(id));
    for id in held {
        if !out.dropped.contains(id) {
            out.dropped.push(id.clone());
        }
    }
    let roots = roots
        .iter()
        .filter(|id| !held.contains(id))
        .cloned()
        .collect();
    (out, roots)
}

/// Plans a move. Pure: the same inputs always give the same plan.
pub fn plan(
    graph: &Graph,
    request: &Request,
    decisions: &Decisions,
    policy: MissingPolicy,
) -> Result<Plan, PlanError> {
    plan_with_reuse(graph, request, decisions, policy, &BTreeMap::new())
}

/// Plans a move as `plan`, where `reuse` maps each dependency template the target
/// already has identical to that target template. Such a template is not asked
/// about: it is listed in `Plan::reused` and its copy reuses the target's template.
/// Only dependencies are reused, never a root.
pub fn plan_with_reuse(
    graph: &Graph,
    request: &Request,
    decisions: &Decisions,
    policy: MissingPolicy,
    reuse: &BTreeMap<ObjectId, ObjectId>,
) -> Result<Plan, PlanError> {
    let source = source_space(graph, &request.roots, &request.target)?;
    let mut walk = Walk::new(graph, request, decisions, policy, source, reuse);
    walk.run();
    Ok(walk.finish())
}
