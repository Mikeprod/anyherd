//! `anyherd list`: the objects that match a filter, across all spaces. The
//! matching is the TUI's (`anyherd_core::filter`), so both read the same string.

use anyherd_backend::Backend;
use anyherd_core::{parse_filter, Filter, FilterError, ObjectSummary, Space, SpaceId};
#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub space: String,
    pub id: String,
    pub name: String,
}

/// Lists every space, applying the filter's type term per space.
pub async fn run<B: Backend>(backend: &B, filter_text: &str) -> anyhow::Result<Vec<Row>> {
    let filter = parse_filter(filter_text)?;
    filter.check_supported()?;
    let mut rows = Vec::new();
    let mut some_space_has_type = !filter.has_type_term();
    for space in backend.spaces().await? {
        if let Some(objects) = objects_in(backend, &filter, &space.id).await? {
            some_space_has_type = true;
            rows.extend(select_rows(&filter, &space, &objects));
        }
    }
    if !some_space_has_type {
        return Err(no_type_error(&filter));
    }
    Ok(rows)
}

/// The objects of `space` that the type term allows. `None` when the space has
/// no type matching the term, so the space contributes nothing.
async fn objects_in<B: Backend>(
    backend: &B,
    filter: &Filter,
    space: &SpaceId,
) -> anyhow::Result<Option<Vec<ObjectSummary>>> {
    // `archived` lists the space's Bin, as the TUI does. A Bin filter has no type term.
    if filter.shows_bin() {
        return Ok(Some(backend.archived_objects(space).await?));
    }
    if !filter.has_type_term() {
        return Ok(Some(backend.objects(space, None).await?));
    }
    let types = backend.types(space).await?;
    match filter.type_key(&types) {
        Ok(key) => Ok(Some(backend.objects(space, key.as_deref()).await?)),
        Err(FilterError::NoType(_)) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// The error for a type term that no space has. An empty type list makes
/// `type_key` fail with exactly that error.
fn no_type_error(filter: &Filter) -> anyhow::Error {
    match filter.type_key(&[]) {
        Err(error) => error.into(),
        Ok(_) => anyhow::anyhow!("no type matches the filter"),
    }
}

pub fn select_rows(filter: &Filter, space: &Space, objects: &[ObjectSummary]) -> Vec<Row> {
    objects
        .iter()
        .filter(|object| filter.matches(object, &space.name))
        .map(|object| Row {
            space: space.name.clone(),
            id: object.id.to_string(),
            name: object.name.clone(),
        })
        .collect()
}

pub fn format_row(row: &Row) -> String {
    format!("{}	{}	{}", row.space, row.id, row.name)
}
