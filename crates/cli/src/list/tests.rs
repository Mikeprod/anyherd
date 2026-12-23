use super::*;

use anyherd_backend::Backend;

use anyherd_core::{ObjectSummary, Space, SpaceId};

use anyherd_backend::Result;
use anyherd_core::{ObjectId, ObjectType};
use std::future::Future;

/// Two spaces: Work has a task and a note, Personal has a note.
struct FakeBackend {
    spaces: Vec<Space>,
    types: Vec<(SpaceId, ObjectType)>,
    /// Each object with the key of its type.
    objects: Vec<(ObjectSummary, String)>,
    /// Objects in each space's Bin. They are not in `objects`.
    archived: Vec<ObjectSummary>,
}

fn space(id: &str, name: &str) -> Space {
    Space {
        id: SpaceId::new(id),
        name: name.into(),
    }
}

fn object_type(key: &str) -> ObjectType {
    ObjectType {
        key: key.into(),
        name: key.into(),
    }
}

fn object(id: &str, space: &str, name: &str, type_key: &str) -> (ObjectSummary, String) {
    (
        ObjectSummary {
            id: ObjectId::new(id),
            space: SpaceId::new(space),
            name: name.into(),
            type_key: type_key.into(),
            template_for: None,
            template_default: false,
        },
        type_key.into(),
    )
}

fn fixture() -> FakeBackend {
    FakeBackend {
        spaces: vec![space("s1", "Work"), space("s2", "Personal")],
        types: vec![
            (SpaceId::new("s1"), object_type("task")),
            (SpaceId::new("s1"), object_type("note")),
            (SpaceId::new("s2"), object_type("note")),
        ],
        objects: vec![
            object("o1", "s1", "Write roadmap", "task"),
            object("o2", "s1", "Groceries", "note"),
            object("o3", "s2", "Roadmap review", "note"),
        ],
        archived: vec![object("o4", "s1", "Old roadmap draft", "task").0],
    }
}

impl Backend for FakeBackend {
    fn spaces(&self) -> impl Future<Output = Result<Vec<Space>>> + Send {
        let spaces = self.spaces.clone();
        async move { Ok(spaces) }
    }

    fn objects(
        &self,
        space: &SpaceId,
        type_key: Option<&str>,
    ) -> impl Future<Output = Result<Vec<ObjectSummary>>> + Send {
        let found: Vec<ObjectSummary> = self
            .objects
            .iter()
            .filter(|(o, key)| &o.space == space && type_key.is_none_or(|k| k == key))
            .map(|(o, _)| o.clone())
            .collect();
        async move { Ok(found) }
    }

    fn archived_objects(
        &self,
        space: &SpaceId,
    ) -> impl Future<Output = Result<Vec<ObjectSummary>>> + Send {
        let found: Vec<ObjectSummary> = self
            .archived
            .iter()
            .filter(|o| &o.space == space)
            .cloned()
            .collect();
        async move { Ok(found) }
    }

    fn types(&self, space: &SpaceId) -> impl Future<Output = Result<Vec<ObjectType>>> + Send {
        let found: Vec<ObjectType> = self
            .types
            .iter()
            .filter(|(s, _)| s == space)
            .map(|(_, t)| t.clone())
            .collect();
        async move { Ok(found) }
    }

    async fn type_property_defs(
        &self,
        _space: &SpaceId,
        _type_key: &str,
    ) -> Result<Vec<anyherd_core::schema::PropertyDef>> {
        Ok(Vec::new())
    }

    async fn object_markdown(&self, _space: &SpaceId, _id: &ObjectId) -> Result<String> {
        Ok(String::new())
    }

    async fn object_property_refs(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _keys: &std::collections::BTreeSet<String>,
    ) -> Result<std::collections::BTreeMap<String, Vec<ObjectId>>> {
        unimplemented!()
    }

    async fn object_body_links(&self, _space: &SpaceId, _id: &ObjectId) -> Result<Vec<ObjectId>> {
        unimplemented!()
    }

    async fn object_mentions(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> Result<Vec<anyherd_core::mention::Mention>> {
        unimplemented!()
    }

    async fn object_node(
        &self,
        space: &SpaceId,
        id: &ObjectId,
        _reference_keys: &std::collections::BTreeSet<String>,
    ) -> Result<anyherd_core::plan::Node> {
        Ok(anyherd_core::plan::Node {
            id: id.clone(),
            space: space.clone(),
            name: String::new(),
            type_key: String::new(),
            refs: Vec::new(),
        })
    }

    async fn properties(&self, _space: &SpaceId) -> Result<Vec<anyherd_core::Property>> {
        Ok(Vec::new())
    }

    async fn object_properties(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
    ) -> Result<std::collections::BTreeMap<String, anyherd_core::PropertyValue>> {
        Ok(std::collections::BTreeMap::new())
    }

    async fn type_property_keys(&self, _space: &SpaceId, _type_key: &str) -> Result<Vec<String>> {
        Ok(Vec::new())
    }

    async fn set_property(
        &self,
        _space: &SpaceId,
        _id: &ObjectId,
        _key: &str,
        _value: &anyherd_core::PropertyValue,
    ) -> Result<Vec<String>> {
        Ok(Vec::new())
    }

    async fn create_property(&self, _: &SpaceId, _: &str, _: &str) -> Result<()> {
        unimplemented!("not used by the list tests")
    }

    async fn create_type(
        &self,
        _: &SpaceId,
        _: &str,
        _: &str,
        _: &[anyherd_core::schema::PropertyDef],
        _: Option<&str>,
    ) -> Result<()> {
        unimplemented!("not used by the list tests")
    }

    async fn type_plural_name(&self, _: &SpaceId, _: &str) -> Result<Option<String>> {
        unimplemented!("not used by the list tests")
    }

    async fn add_type_property(
        &self,
        _: &SpaceId,
        _: &str,
        _: &str,
        _: &str,
        _: Option<&str>,
    ) -> Result<()> {
        unimplemented!("not used by the list tests")
    }
    async fn create_object(
        &self,
        _: &SpaceId,
        _: &str,
        _: &str,
        _: &str,
        _: &std::collections::BTreeMap<String, anyherd_core::PropertyValue>,
    ) -> Result<anyherd_core::ObjectId> {
        unimplemented!("not used by the list tests")
    }
    async fn place_body_link(
        &self,
        _: &SpaceId,
        _: &anyherd_core::ObjectId,
        _: &str,
        _: &anyherd_core::ObjectId,
        _: &anyherd_core::body_link::LinkStyle,
    ) -> Result<()> {
        unimplemented!("not used by the list tests")
    }
    async fn set_references(
        &self,
        _: &SpaceId,
        _: &anyherd_core::ObjectId,
        _: &str,
        _: &[anyherd_core::ObjectId],
    ) -> Result<()> {
        unimplemented!("not used by the list tests")
    }
    async fn referrers(
        &self,
        _: &SpaceId,
        _: &anyherd_core::ObjectId,
        _: &std::collections::BTreeSet<String>,
    ) -> Result<Vec<ObjectSummary>> {
        unimplemented!("not used by the list tests")
    }
}

fn ids(rows: &[Row]) -> Vec<&str> {
    rows.iter().map(|row| row.id.as_str()).collect()
}

#[tokio::test]
async fn an_empty_filter_lists_every_object_of_every_space() {
    let rows = run(&fixture(), "").await.unwrap();
    assert_eq!(ids(&rows), ["o1", "o2", "o3"]);
}

#[tokio::test]
async fn name_terms_match_across_spaces() {
    let rows = run(&fixture(), "name:roadmap").await.unwrap();
    assert_eq!(ids(&rows), ["o1", "o3"]);
}

#[tokio::test]
async fn archived_lists_the_bin_and_the_active_list_leaves_it_out() {
    let rows = run(&fixture(), "archived").await.unwrap();
    assert_eq!(ids(&rows), ["o4"]);
    let active = run(&fixture(), "").await.unwrap();
    assert!(!ids(&active).contains(&"o4"));
}

#[tokio::test]
async fn space_term_selects_one_space() {
    let rows = run(&fixture(), "space:personal").await.unwrap();
    assert_eq!(ids(&rows), ["o3"]);
    assert_eq!(rows[0].space, "Personal");
}

#[tokio::test]
async fn a_type_term_is_resolved_per_space_and_skips_spaces_without_it() {
    // Personal has no `task` type, so only Work is listed, and that is not an error.
    let rows = run(&fixture(), "type:task").await.unwrap();
    assert_eq!(ids(&rows), ["o1"]);
}

#[tokio::test]
async fn a_type_no_space_has_is_an_error() {
    let error = run(&fixture(), "type=project").await.unwrap_err();
    assert!(error.to_string().contains("no type matches"));
}

#[tokio::test]
async fn terms_the_backend_cannot_evaluate_are_an_error() {
    let error = run(&fixture(), "tag:urgent").await.unwrap_err();
    assert!(error.to_string().contains("`tag`"));
}

#[tokio::test]
async fn invalid_filter_text_is_an_error() {
    assert!(run(&fixture(), "foo:bar").await.is_err());
}

#[test]
fn rows_are_tab_separated_space_id_name() {
    let row = Row {
        space: "Work".into(),
        id: "o1".into(),
        name: "Write roadmap".into(),
    };
    assert_eq!(format_row(&row), "Work\to1\tWrite roadmap");
}
