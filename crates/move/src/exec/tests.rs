use super::*;

use std::collections::BTreeMap;

use anyterm_backend::BackendError;

use anyterm_core::mention::Mention;

use anyterm_core::plan::Plan;

use anyterm_core::{ObjectId, PropertyValue, SpaceId};

use crate::log::Record;

use std::sync::Mutex;

use anyterm_core::plan::Node;

mod backup_tests;
mod block_copy_tests;
mod body_link_tests;
mod default_tests;
mod delete_tests;
mod duplicate_tests;
mod fake_backend;
mod file_block_tests;
mod icon_tests;
mod journal_tests;
mod link_tests;
mod mention_tests;
mod plan_read_tests;
mod recover_tests;
mod refusal_tests;
mod template_tests;
mod verify_content_tests;

fn id(value: &str) -> ObjectId {
    ObjectId::new(value)
}

fn plan(to_move: &[&str], already: &[&str], dropped: &[&str]) -> Plan {
    Plan {
        source: SpaceId::new("src"),
        target: SpaceId::new("dst"),
        to_move: to_move.iter().map(|v| id(v)).collect(),
        reused: BTreeMap::new(),
        already_in_target: already.iter().map(|v| id(v)).collect(),
        references: Vec::new(),
        dropped: dropped.iter().map(|v| id(v)).collect(),
        in_bin: Vec::new(),
        pending: Vec::new(),
        needs_fetch: Vec::new(),
    }
}

/// The blocks a body of these lines reads as: one paragraph block per non-empty line.
fn markdown_blocks(markdown: &str) -> Vec<serde_json::Value> {
    markdown
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::json!({ "type": "paragraph", "text": line }))
        .collect()
}

/// A `link` block to `target`, as the block read gives it.
fn link_block(target: &str) -> serde_json::Value {
    serde_json::json!({ "type": "link", "object_id": target })
}

fn source(value: &str, refs: &[(&str, &[&str])]) -> Copyable {
    Copyable {
        icon: None,
        id: id(value),
        type_key: "task".into(),
        name: value.into(),
        markdown: String::new(),
        blocks: Vec::new(),
        scalars: BTreeMap::new(),
        references: refs
            .iter()
            .map(|(key, ids)| (key.to_string(), ids.iter().map(|v| id(v)).collect()))
            .collect(),
        body_links: Vec::new(),
        mentions: Vec::new(),
        members: Vec::new(),
        template: None,
    }
}

/// A source whose markdown reads `See <text>, <text>.`, with a mention of
/// each `(object, text)` pair.
fn source_with_mentions(value: &str, mentions: &[(&str, &str)]) -> Copyable {
    let texts: Vec<&str> = mentions.iter().map(|(_, text)| *text).collect();
    let mut copy = source(value, &[]);
    copy.markdown = format!("See {}.", texts.join(", "));
    // The block read returns each mention with its markup in the text.
    let marked: Vec<String> = mentions
        .iter()
        .map(|(object, text)| anyterm_core::mention::markup(&id(object), text))
        .collect();
    copy.blocks = vec![serde_json::json!({
        "type": "paragraph",
        "text": format!("See {}.", marked.join(", ")),
    })];
    copy.mentions = mentions
        .iter()
        .map(|(object, text)| Mention {
            object: id(object),
            text: text.to_string(),
        })
        .collect();
    copy
}

fn unused() -> BackendError {
    BackendError::Config("not used by the executor tests".into())
}

/// An in-memory target. It records creates and reference writes, and can be
/// told to refuse a create or to lose reference writes.
#[derive(Default)]
struct Fake {
    state: Mutex<FakeState>,
    fail_create_named: Option<String>,
    drop_reference_writes: bool,
    /// A delete of this object is refused, and nothing changes.
    fail_delete_of: Option<String>,
    /// A read of this object (its node, which the copy and the checks read first) is refused.
    fail_read_of: Option<String>,
    /// Each created copy keeps a changed body and no property values, as a
    /// target that lost a write would.
    alter_copies: bool,
}

#[derive(Default)]
struct FakeState {
    next: usize,
    nodes: BTreeMap<ObjectId, Node>,
    refs: BTreeMap<(ObjectId, String), Vec<ObjectId>>,
    created: Vec<String>,
    /// The markdown each object was created with, markup included.
    bodies: BTreeMap<ObjectId, String>,
    props: BTreeMap<ObjectId, BTreeMap<String, PropertyValue>>,
    /// The targets of each object's `link` blocks, in the order they were added.
    links: BTreeMap<ObjectId, Vec<ObjectId>>,
    /// The style of each source link block, by source object and target.
    link_styles: BTreeMap<ObjectId, BTreeMap<ObjectId, anyterm_core::body_link::LinkStyle>>,
    /// The style each body link was placed with, in order.
    placed_styles: Vec<anyterm_core::body_link::LinkStyle>,
    /// The blocks each object was written with, in order, as given.
    written: BTreeMap<ObjectId, Vec<serde_json::Value>>,
    /// The emoji icon each copy was given, by copy id.
    icons: BTreeMap<ObjectId, String>,
    /// The objects deleted, in order.
    deleted: Vec<String>,
    /// Source objects in the Bin. The object list leaves them out, as the API does.
    bin: std::collections::BTreeSet<ObjectId>,
    /// The members of each collection, in order.
    collections: BTreeMap<ObjectId, Vec<ObjectId>>,
    /// The bytes of each file object in the source, for `download_file`.
    files: BTreeMap<ObjectId, Vec<u8>>,
    /// Each template's type and blocks, by its id.
    template_docs: BTreeMap<ObjectId, (String, serde_json::Value)>,
    /// The default template of each type, in the target and the source alike.
    defaults: BTreeMap<String, ObjectId>,
    /// Ids the spaces answer 404 for: not in the space read.
    absent: std::collections::BTreeSet<ObjectId>,
    /// Ids the spaces answer 410 for: deleted for good.
    gone: std::collections::BTreeSet<ObjectId>,
}

/// The markdown a template with these blocks reads as: its block texts, one a line.
fn markdown_of_blocks(blocks: &serde_json::Value) -> String {
    blocks
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|block| block["text"].as_str().map(str::to_owned))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Paragraph blocks with these texts, as a template's document holds them.
fn paragraphs(texts: &[&str]) -> serde_json::Value {
    texts
        .iter()
        .enumerate()
        .map(|(index, text)| {
            serde_json::json!({ "id": format!("b{index}"), "type": "paragraph", "text": text })
        })
        .collect()
}

impl Fake {
    /// Puts an object in the Bin, as an earlier delete would have.
    fn archive(&self, value: &str) {
        self.state.lock().unwrap().bin.insert(id(value));
    }

    fn body_links_of(&self, owner: &str) -> Vec<ObjectId> {
        self.state
            .lock()
            .unwrap()
            .links
            .get(&id(owner))
            .cloned()
            .unwrap_or_default()
    }

    fn seed(&self, node: Node) {
        self.state
            .lock()
            .unwrap()
            .nodes
            .insert(node.id.clone(), node);
    }

    /// An object that already sits in the target, with its body and values.
    fn seed_in_target(
        &self,
        value: &str,
        name: &str,
        body: &str,
        values: BTreeMap<String, PropertyValue>,
    ) {
        let mut state = self.state.lock().unwrap();
        state.nodes.insert(
            id(value),
            Node {
                id: id(value),
                space: SpaceId::new("dst"),
                name: name.into(),
                type_key: "task".into(),
                refs: Vec::new(),
            },
        );
        state.bodies.insert(id(value), body.to_owned());
        state.props.insert(id(value), values);
    }

    /// A template in `space`: its node, its document, its body and, when `default`,
    /// its type's default.
    fn seed_template(
        &self,
        space: &str,
        value: &str,
        name: &str,
        template_for: &str,
        blocks: serde_json::Value,
        default: bool,
    ) {
        let mut state = self.state.lock().unwrap();
        state.nodes.insert(
            id(value),
            Node {
                id: id(value),
                space: SpaceId::new(space),
                name: name.into(),
                type_key: "template".into(),
                refs: Vec::new(),
            },
        );
        state.bodies.insert(id(value), markdown_of_blocks(&blocks));
        state
            .template_docs
            .insert(id(value), (template_for.into(), blocks));
        if default {
            state.defaults.insert(template_for.into(), id(value));
        }
    }

    fn default_of(&self, type_key: &str) -> Option<ObjectId> {
        self.state.lock().unwrap().defaults.get(type_key).cloned()
    }

    fn created(&self) -> Vec<String> {
        self.state.lock().unwrap().created.clone()
    }

    fn deleted(&self) -> Vec<String> {
        self.state.lock().unwrap().deleted.clone()
    }

    fn body_of(&self, owner: &str) -> String {
        self.state
            .lock()
            .unwrap()
            .bodies
            .get(&id(owner))
            .cloned()
            .unwrap_or_default()
    }

    fn refs_of(&self, owner: &str, key: &str) -> Option<Vec<ObjectId>> {
        self.state
            .lock()
            .unwrap()
            .refs
            .get(&(id(owner), key.to_owned()))
            .cloned()
    }
}

/// The copy the journal made for `old`.
fn copy_named(journal: &[Record], old: &str) -> String {
    journal
        .iter()
        .find_map(|record| match record {
            Record::Copy { old: from, new } if from == old => Some(new.clone()),
            _ => None,
        })
        .expect("the object was copied")
}

fn copy_record(old: &str, new: &str) -> Record {
    Record::Copy {
        old: old.into(),
        new: new.into(),
    }
}

fn intent_record(old: &str) -> Record {
    Record::CopyIntent {
        old: old.into(),
        type_key: "task".into(),
        at: 0,
    }
}

/// The journal with each intent's time cleared. The time is the clock's, so a
/// test compares the rest of the record.
fn without_times(journal: Vec<Record>) -> Vec<Record> {
    journal
        .into_iter()
        .map(|record| match record {
            Record::CopyIntent { old, type_key, .. } => Record::CopyIntent {
                old,
                type_key,
                at: 0,
            },
            other => other,
        })
        .collect()
}
