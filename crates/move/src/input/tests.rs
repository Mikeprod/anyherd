use std::collections::BTreeMap;

use anyterm_core::plan::{Node, Via};

use anyterm_core::{ObjectId, PropertyValue, SpaceId};

use crate::exec::Copyable;

use super::{add_members, vias_of};
use anyterm_core::body_link::content_of;
use anyterm_core::mention::Mention;

fn copy_with(mentions: &[&str], references: &[(&str, &[&str])], body: &[&str]) -> Copyable {
    Copyable {
        icon: None,
        id: ObjectId::new("a"),
        type_key: "task".into(),
        name: "a".into(),
        markdown: String::new(),
        blocks: Vec::new(),
        scalars: BTreeMap::<String, PropertyValue>::new(),
        references: references
            .iter()
            .map(|(key, ids)| {
                (
                    key.to_string(),
                    ids.iter().map(|id| ObjectId::new(*id)).collect(),
                )
            })
            .collect(),
        body_links: body.iter().map(|id| ObjectId::new(*id)).collect(),
        mentions: mentions
            .iter()
            .map(|id| Mention {
                object: ObjectId::new(*id),
                text: id.to_string(),
            })
            .collect(),
        members: Vec::new(),
        template: None,
    }
}

#[test]
fn a_mention_and_a_property_link_are_both_listed_as_vias() {
    let copy = copy_with(&["b"], &[("linked", &["b"])], &[]);
    let vias = vias_of(&copy);
    assert!(vias.contains(&(ObjectId::new("b"), Via::Mention)));
    assert!(vias.contains(&(ObjectId::new("b"), Via::Property("linked".into()))));
}

#[test]
fn a_body_link_and_a_member_are_listed_as_vias() {
    let mut copy = copy_with(&[], &[], &["d"]);
    copy.members = vec![ObjectId::new("m")];
    let vias = vias_of(&copy);
    assert_eq!(
        vias,
        [
            (ObjectId::new("d"), Via::BodyLink),
            (ObjectId::new("m"), Via::Member),
        ]
    );
}

#[test]
fn a_collections_members_become_its_references_once_each() {
    let mut node = Node {
        id: ObjectId::new("set"),
        space: SpaceId::new("src"),
        name: "set".into(),
        type_key: "collection".into(),
        refs: vec![ObjectId::new("first")],
    };
    add_members(
        &mut node,
        vec![ObjectId::new("second"), ObjectId::new("first")],
    );
    let refs: Vec<&str> = node.refs.iter().map(|id| id.as_str()).collect();
    assert_eq!(refs, ["first", "second"]);
}

#[test]
fn the_description_line_is_removed_from_the_body_once() {
    let body = "Write the spike.   \nFirst step\nWrite the spike.\n";
    assert_eq!(
        content_of(body, "", Some("Write the spike.")),
        "First step\nWrite the spike."
    );
}

#[test]
fn a_body_without_the_description_is_unchanged() {
    let body = "First step\n";
    assert_eq!(content_of(body, "", Some("Other")), body);
    assert_eq!(content_of(body, "", None), body);
    assert_eq!(content_of(body, "", Some("  ")), body);
}

/// The API writes the title `# name` first and the description under it. Neither is
/// body, so a copy written from the content does not repeat them.
#[test]
fn the_title_and_the_description_are_not_body() {
    let read = "# Task   \nWrite the spike.   \nFirst step   \n";
    assert_eq!(
        content_of(read, "Task", Some("Write the spike.")),
        "First step   "
    );
}

/// A description that reads like the title is still the description line, under it.
#[test]
fn a_description_equal_to_the_title_removes_its_own_line() {
    let read = "# Task\nTask\nBody\n";
    assert_eq!(content_of(read, "Task", Some("Task")), "Body");
}

/// A title that is not the first line is body, as a `#` heading the user wrote is.
#[test]
fn a_title_that_is_not_the_first_line_stays() {
    let body = "Intro\n# Task\nFirst step\n";
    assert_eq!(content_of(body, "Task", None), body);
}

/// A target that is both a body link and a mention keeps both vias, so the review says
/// why it is listed and the copy keeps the body link.
#[test]
fn a_target_that_is_a_body_link_and_a_mention_has_both_vias() {
    let copy = copy_with(&["b"], &[], &["b"]);
    let vias = vias_of(&copy);
    assert!(vias.contains(&(ObjectId::new("b"), Via::Mention)));
    assert!(vias.contains(&(ObjectId::new("b"), Via::BodyLink)));
}
