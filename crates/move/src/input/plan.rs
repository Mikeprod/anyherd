use super::{read_copyable, reference_keys};

use std::collections::{BTreeMap, BTreeSet};

use anyherd_backend::Backend;

use anyherd_core::plan::{
    self, Decision, Decisions, Graph, MissingPolicy, Node, Plan, Request, Via,
};

use anyherd_core::{ObjectId, SpaceId};

use crate::exec::{Copyable, ExecError};

/// Adds a collection's members to its node's references, each once. The planner
/// then lists them as dependencies, as it does for the executor's copy.
pub fn add_members(node: &mut Node, members: Vec<ObjectId>) {
    for member in members {
        if !node.refs.contains(&member) {
            node.refs.push(member);
        }
    }
}

/// The plan for moving `roots` from `source` to `target`, and the data for each
/// object it moves. Reads the source space until the planner has what it needs,
/// deciding every dependency Move. Writes nothing.
pub async fn build_plan<B: Backend>(
    backend: &B,
    source: &SpaceId,
    target: &SpaceId,
    roots: &[ObjectId],
) -> Result<(Plan, Vec<Copyable>), ExecError> {
    let keys = reference_keys(backend, source).await?;
    let request = Request {
        roots: roots.to_vec(),
        target: target.clone(),
    };
    let mut gathered = Gathered::default();
    let mut wanted = roots.to_vec();
    loop {
        for id in std::mem::take(&mut wanted) {
            if gathered.data.contains_key(&id) {
                continue;
            }
            gathered.read(backend, source, target, &keys, id).await?;
        }
        let current = plan::plan(
            &gathered.graph,
            &request,
            &gathered.decisions,
            MissingPolicy::Ask,
        )?;
        if current.needs_fetch.is_empty() && current.pending.is_empty() {
            let sources = gathered.sources_of(&current)?;
            return Ok((current, sources));
        }
        wanted = current.needs_fetch.clone();
        for pending in &current.pending {
            gathered
                .decisions
                .insert(pending.id.clone(), Decision::Move);
        }
    }
}

/// What `build_plan` has read so far: the graph, the data of each object read, and
/// the decisions made for the objects that cannot be read from the source.
#[derive(Default)]
struct Gathered {
    graph: Graph,
    data: BTreeMap<ObjectId, Copyable>,
    decisions: Decisions,
    mention_targets: BTreeSet<ObjectId>,
    body_targets: BTreeSet<ObjectId>,
}

impl Gathered {
    /// Reads one object from the source. A link to an object the source cannot answer is
    /// settled here: found in the target, or decided as a Drop or a Reference.
    async fn read<B: Backend>(
        &mut self,
        backend: &B,
        source: &SpaceId,
        target: &SpaceId,
        keys: &BTreeSet<String>,
        id: ObjectId,
    ) -> Result<(), ExecError> {
        match read_copyable(backend, source, &id, keys).await {
            Ok(copy) => {
                if backend.object_archived(source, &copy.id).await? {
                    self.graph.mark_archived(copy.id.clone());
                }
                self.record(source, id, copy);
                Ok(())
            }
            // A mention or body link can point at an object the source cannot answer.
            // It is read from the target: found there, it is already in place.
            Err(ExecError::Backend(error)) if error.is_not_found() && self.is_link_target(&id) => {
                self.settle_in_target(backend, target, id, keys).await
            }
            // An object deleted for good is in no space. Like the TUI setup, a mention
            // or body link to it is dropped, so the copy keeps only the text.
            Err(ExecError::Backend(error)) if error.is_gone() && self.is_link_target(&id) => {
                self.decisions.insert(id, Decision::Drop);
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Whether some copy so far mentions `id` or links to it from a body.
    fn is_link_target(&self, id: &ObjectId) -> bool {
        self.mention_targets.contains(id) || self.body_targets.contains(id)
    }

    /// Adds a copy that was read to the graph and remembers its links.
    fn record(&mut self, source: &SpaceId, id: ObjectId, copy: Copyable) {
        self.graph.insert(Node {
            id: copy.id.clone(),
            space: source.clone(),
            name: copy.name.clone(),
            type_key: copy.type_key.clone(),
            refs: outgoing(&copy),
        });
        self.graph.set_links(copy.id.clone(), vias_of(&copy));
        self.mention_targets
            .extend(copy.mentions.iter().map(|m| m.object.clone()));
        self.body_targets.extend(copy.body_links.iter().cloned());
        self.data.insert(id, copy);
    }

    /// A link the source cannot answer: the target's node is used when the target has it.
    async fn settle_in_target<B: Backend>(
        &mut self,
        backend: &B,
        target: &SpaceId,
        id: ObjectId,
        keys: &BTreeSet<String>,
    ) -> Result<(), ExecError> {
        match read_in_target(backend, target, &id, keys).await? {
            Some(node) => self.graph.insert(node),
            // Like the TUI setup, a body link no space can read is dropped:
            // its text stays in the copy. A Reference cannot keep it.
            None if self.body_targets.contains(&id) => {
                self.decisions.insert(id, Decision::Drop);
            }
            // A mention into another space is kept as a Reference, not copied.
            None => {
                self.decisions.insert(id, Decision::Reference);
            }
        }
        Ok(())
    }

    /// The data of each object the plan moves, in the plan's order.
    fn sources_of(&self, plan: &Plan) -> Result<Vec<Copyable>, ExecError> {
        plan.to_move
            .iter()
            .map(|id| {
                self.data
                    .get(id)
                    .cloned()
                    .ok_or_else(|| ExecError::MissingSource(id.clone()))
            })
            .collect()
    }
}

/// The node of `id` as it is in `target`, or `None` when the target does not hold it.
async fn read_in_target<B: Backend>(
    backend: &B,
    target: &SpaceId,
    id: &ObjectId,
    keys: &BTreeSet<String>,
) -> Result<Option<Node>, ExecError> {
    match backend.object_node(target, id, keys).await {
        Ok(node) => Ok(Some(node)),
        Err(error) if error.is_not_found() => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// How one source object links to each target, read the same way as
/// `read_copyable`. The review shows these as the reason a dependency is listed.
/// Body links are the `link` blocks. A target that is both a body link and a mention
/// has both vias.
pub async fn links_of<B: Backend>(
    backend: &B,
    space: &SpaceId,
    id: &ObjectId,
    keys: &BTreeSet<String>,
) -> Result<Vec<(ObjectId, Via)>, ExecError> {
    let mentions = backend.object_mentions(space, id).await?;
    let node = backend.object_node(space, id, &BTreeSet::new()).await?;
    let mut links = Vec::new();
    for (key, targets) in backend.object_property_refs(space, id, keys).await? {
        links.extend(
            targets
                .into_iter()
                .map(|target| (target, Via::Property(key.clone()))),
        );
    }
    let body_links = backend.object_body_links(space, id).await?;
    links.extend(body_links.into_iter().map(|target| (target, Via::BodyLink)));
    let blocks = backend.object_blocks(space, id).await?;
    links.extend(
        anyherd_backend::file_block_targets(&blocks)
            .into_iter()
            .map(|target| (target, Via::FileBlock)),
    );
    links.extend(
        mentions
            .into_iter()
            .map(|mention| (mention.object, Via::Mention)),
    );
    if node.type_key == "collection" {
        let members = backend.collection_items(space, id).await?;
        links.extend(members.into_iter().map(|target| (target, Via::Member)));
    }
    Ok(links)
}

/// How a copy links to each target. The planner uses it to list why each
/// dependency is there, and to decide what may keep a Reference.
#[must_use]
pub fn vias_of(copy: &Copyable) -> Vec<(ObjectId, Via)> {
    let mut links = Vec::new();
    links.extend(
        anyherd_backend::file_block_targets(&copy.blocks)
            .into_iter()
            .map(|target| (target, Via::FileBlock)),
    );
    for (key, targets) in &copy.references {
        links.extend(
            targets
                .iter()
                .map(|target| (target.clone(), Via::Property(key.clone()))),
        );
    }
    links.extend(copy.body_links.iter().map(|t| (t.clone(), Via::BodyLink)));
    links.extend(
        copy.mentions
            .iter()
            .map(|m| (m.object.clone(), Via::Mention)),
    );
    links.extend(copy.members.iter().map(|t| (t.clone(), Via::Member)));
    links
}

/// Every outgoing reference of a copy: its property links, its body links, its
/// mentions and, for a collection, its items.
pub(super) fn outgoing(copy: &Copyable) -> Vec<ObjectId> {
    let mut refs: Vec<ObjectId> = copy
        .references
        .values()
        .flatten()
        .chain(copy.body_links.iter())
        .chain(copy.mentions.iter().map(|mention| &mention.object))
        .chain(copy.members.iter())
        .cloned()
        .collect();
    refs.extend(anyherd_backend::file_block_targets(&copy.blocks));
    refs
}
