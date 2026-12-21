use super::{Copyable, ExecError};

use std::collections::BTreeMap;

use anyterm_core::ObjectId;

use crate::log::{self, Record};

pub(super) fn source_for<'a>(
    sources: &'a [Copyable],
    id: &ObjectId,
) -> Result<&'a Copyable, ExecError> {
    sources
        .iter()
        .find(|source| source.id == *id)
        .ok_or_else(|| ExecError::MissingSource(id.clone()))
}

pub(super) fn copy_of<'a>(
    copies: &'a BTreeMap<ObjectId, ObjectId>,
    id: &ObjectId,
) -> Result<&'a ObjectId, ExecError> {
    copies.get(id).ok_or_else(|| ExecError::NoCopy(id.clone()))
}

pub(super) fn copy_pairs(records: &[Record]) -> BTreeMap<ObjectId, ObjectId> {
    log::id_map(records)
        .into_iter()
        .map(|(old, new)| (ObjectId::new(old), ObjectId::new(new)))
        .collect()
}

pub(super) fn texts(ids: &[ObjectId]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}
