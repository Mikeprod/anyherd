use super::*;

use std::collections::BTreeMap;

use anyterm_backend::Backend;

use anyterm_core::plan::Plan;

use anyterm_core::{ObjectId, SpaceId};

use crate::exec::{Copyable, ExecError};

use std::collections::BTreeSet;
use std::sync::Mutex;

use anyterm_backend::{BackendError, Result};
use anyterm_core::mention::Mention;
use anyterm_core::plan::Node;
use anyterm_core::schema::PropertyDef;
use anyterm_core::{ObjectSummary, ObjectType, Property, PropertyValue, Space};

fn id(value: &str) -> ObjectId {
    ObjectId::new(value)
}

fn file_source(value: &str, name: &str) -> Copyable {
    Copyable {
        icon: None,
        id: id(value),
        type_key: "file".into(),
        name: name.into(),
        markdown: String::new(),
        blocks: Vec::new(),
        scalars: BTreeMap::new(),
        references: BTreeMap::new(),
        body_links: Vec::new(),
        mentions: Vec::new(),
        members: Vec::new(),
        template: None,
    }
}

fn plan(to_move: &[&str]) -> Plan {
    Plan {
        source: SpaceId::new("src"),
        target: SpaceId::new("dst"),
        to_move: to_move.iter().map(|v| id(v)).collect(),
        reused: BTreeMap::new(),
        already_in_target: Vec::new(),
        references: Vec::new(),
        dropped: Vec::new(),
        in_bin: Vec::new(),
        pending: Vec::new(),
        needs_fetch: Vec::new(),
    }
}

/// An in-memory file store. Files are keyed by space and id. It records each
/// upload's space and name. Other calls are not used by the file copy.
#[derive(Default)]
struct FakeFiles {
    files: Mutex<BTreeMap<(String, String), Vec<u8>>>,
    uploads: Mutex<Vec<(String, String)>>,
}

impl FakeFiles {
    fn with_file(self, space: &str, file: &str, data: &[u8]) -> Self {
        self.files
            .lock()
            .unwrap()
            .insert((space.into(), file.into()), data.to_vec());
        self
    }
}

fn not_used<T>(call: &str) -> T {
    panic!("the file fake does not implement {call}")
}

impl Backend for FakeFiles {
    async fn download_file(&self, space: &SpaceId, id: &ObjectId) -> Result<Vec<u8>> {
        let key = (space.to_string(), id.as_str().to_owned());
        self.files
            .lock()
            .unwrap()
            .get(&key)
            .cloned()
            .ok_or_else(|| BackendError::Config(format!("no file {id} in {space}")))
    }

    async fn upload_file(&self, space: &SpaceId, name: &str, data: &[u8]) -> Result<ObjectId> {
        let mut files = self.files.lock().unwrap();
        let new_id = format!("new{}", files.len() + 1);
        files.insert((space.to_string(), new_id.clone()), data.to_vec());
        self.uploads
            .lock()
            .unwrap()
            .push((space.to_string(), name.to_owned()));
        Ok(ObjectId::new(new_id))
    }

    async fn spaces(&self) -> Result<Vec<Space>> {
        not_used("spaces")
    }
    async fn objects(&self, _: &SpaceId, _: Option<&str>) -> Result<Vec<ObjectSummary>> {
        not_used("objects")
    }
    async fn archived_objects(&self, _: &SpaceId) -> Result<Vec<ObjectSummary>> {
        not_used("archived_objects")
    }
    async fn types(&self, _: &SpaceId) -> Result<Vec<ObjectType>> {
        not_used("types")
    }
    async fn object_markdown(&self, _: &SpaceId, _: &ObjectId) -> Result<String> {
        not_used("object_markdown")
    }
    async fn properties(&self, _: &SpaceId) -> Result<Vec<Property>> {
        not_used("properties")
    }
    async fn object_properties(
        &self,
        _: &SpaceId,
        _: &ObjectId,
    ) -> Result<BTreeMap<String, PropertyValue>> {
        not_used("object_properties")
    }
    async fn object_node(&self, _: &SpaceId, _: &ObjectId, _: &BTreeSet<String>) -> Result<Node> {
        not_used("object_node")
    }
    async fn object_property_refs(
        &self,
        _: &SpaceId,
        _: &ObjectId,
        _: &BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<ObjectId>>> {
        not_used("object_property_refs")
    }
    async fn object_body_links(&self, _: &SpaceId, _: &ObjectId) -> Result<Vec<ObjectId>> {
        not_used("object_body_links")
    }
    async fn object_mentions(&self, _: &SpaceId, _: &ObjectId) -> Result<Vec<Mention>> {
        not_used("object_mentions")
    }
    async fn referrers(
        &self,
        _: &SpaceId,
        _: &ObjectId,
        _: &BTreeSet<String>,
    ) -> Result<Vec<ObjectSummary>> {
        not_used("referrers")
    }
    async fn type_property_defs(&self, _: &SpaceId, _: &str) -> Result<Vec<PropertyDef>> {
        not_used("type_property_defs")
    }
    async fn type_property_keys(&self, _: &SpaceId, _: &str) -> Result<Vec<String>> {
        not_used("type_property_keys")
    }
    async fn set_property(
        &self,
        _: &SpaceId,
        _: &ObjectId,
        _: &str,
        _: &PropertyValue,
    ) -> Result<Vec<String>> {
        not_used("set_property")
    }
    async fn create_property(&self, _: &SpaceId, _: &str, _: &str) -> Result<()> {
        not_used("create_property")
    }
    async fn create_type(
        &self,
        _: &SpaceId,
        _: &str,
        _: &str,
        _: &[anyterm_core::schema::PropertyDef],
        _: Option<&str>,
    ) -> Result<()> {
        not_used("create_type")
    }
    async fn type_plural_name(&self, _: &SpaceId, _: &str) -> Result<Option<String>> {
        not_used("type_plural_name")
    }
    async fn add_type_property(
        &self,
        _: &SpaceId,
        _: &str,
        _: &str,
        _: &str,
        _: Option<&str>,
    ) -> Result<()> {
        not_used("add_type_property")
    }
    async fn create_object(
        &self,
        _: &SpaceId,
        _: &str,
        _: &str,
        _: &str,
        _: &BTreeMap<String, PropertyValue>,
    ) -> Result<ObjectId> {
        not_used("create_object")
    }
    async fn place_body_link(
        &self,
        _: &SpaceId,
        _: &ObjectId,
        _: &str,
        _: &ObjectId,
        _: &anyterm_core::body_link::LinkStyle,
    ) -> Result<()> {
        not_used("place_body_link")
    }
    async fn set_references(
        &self,
        _: &SpaceId,
        _: &ObjectId,
        _: &str,
        _: &[ObjectId],
    ) -> Result<()> {
        not_used("set_references")
    }
}

#[tokio::test]
async fn copy_returns_the_new_id_and_uploads_the_bytes_under_the_source_name() {
    let fake = FakeFiles::default().with_file("src", "f1", b"abc");
    let source = file_source("f1", "a.txt");

    let new = copy_file(&fake, &SpaceId::new("src"), &SpaceId::new("dst"), &source)
        .await
        .unwrap();

    assert_eq!(new, id("new2"));
    let stored = fake.files.lock().unwrap();
    assert_eq!(
        stored.get(&("dst".into(), "new2".into())),
        Some(&b"abc".to_vec())
    );
    let uploads = fake.uploads.lock().unwrap();
    assert_eq!(uploads.as_slice(), [("dst".into(), "a.txt".into())]);
}

#[tokio::test]
async fn copy_propagates_a_missing_source_file() {
    let fake = FakeFiles::default();
    let source = file_source("f1", "a.txt");

    let result = copy_file(&fake, &SpaceId::new("src"), &SpaceId::new("dst"), &source).await;

    assert!(matches!(result, Err(ExecError::Backend(_))));
}

#[tokio::test]
async fn verify_passes_when_the_copy_has_the_same_bytes() {
    let fake = FakeFiles::default()
        .with_file("src", "f1", b"abc")
        .with_file("dst", "new1", b"abc");
    let copies = BTreeMap::from([(id("f1"), id("new1"))]);
    let sources = [file_source("f1", "a.txt")];

    let result = verify(&fake, &plan(&["f1"]), &sources, &copies).await;

    assert!(result.is_ok());
}

#[tokio::test]
async fn verify_fails_with_the_name_and_both_sizes_when_the_bytes_differ() {
    let fake = FakeFiles::default()
        .with_file("src", "f1", b"abc")
        .with_file("dst", "new1", b"abcde");
    let copies = BTreeMap::from([(id("f1"), id("new1"))]);
    let sources = [file_source("f1", "a.txt")];

    let result = verify(&fake, &plan(&["f1"]), &sources, &copies).await;

    match result {
        Err(ExecError::Verify(detail)) => {
            assert!(detail.contains("a.txt"), "{detail}");
            assert!(detail.contains("3 bytes in the source"), "{detail}");
            assert!(detail.contains("5 bytes in the copy"), "{detail}");
        }
        other => panic!("expected a verify error, got {other:?}"),
    }
}

#[tokio::test]
async fn verify_skips_objects_that_are_not_files() {
    let fake = FakeFiles::default();
    let mut task = file_source("t1", "Task");
    task.type_key = "task".into();
    let copies = BTreeMap::from([(id("t1"), id("new1"))]);

    let result = verify(&fake, &plan(&["t1"]), &[task], &copies).await;

    assert!(result.is_ok());
}
