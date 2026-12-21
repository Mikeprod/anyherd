//! Copies of queries (DESIGN.md section 7, step 6). A query stores a filter, not
//! object ids, so the copy is the same type and filters in the target. The type
//! and property keys must exist there (`docs/API-NOTES.md`, "Queries / sets").

use anyterm_backend::{Backend, QueryDefinition};
use anyterm_core::plan::Plan;
use anyterm_core::ObjectId;

use crate::exec::{Copyable, ExecError};

/// Creates the copy of one query in the target: its name, and the type and filters
/// the source query stores. Returns the new id.
pub async fn copy_query<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
) -> Result<ObjectId, ExecError> {
    let definition = backend.query_definition(&plan.source, &source.id).await?;
    Ok(backend
        .create_query(
            &plan.target,
            &source.name,
            &definition.type_key,
            &definition.filters,
        )
        .await?)
}

/// Checks, after the run's verify, that each copied query stores the same type and
/// filters as its source. Objects of other types are skipped.
pub async fn verify<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    copies: &std::collections::BTreeMap<ObjectId, ObjectId>,
) -> Result<(), ExecError> {
    for id in &plan.to_move {
        let Some(source) = sources
            .iter()
            .find(|source| &source.id == id && source.type_key == "query")
        else {
            continue;
        };
        let copy = copies
            .get(id)
            .ok_or_else(|| ExecError::NoCopy(id.clone()))?;
        let original = backend.query_definition(&plan.source, &source.id).await?;
        let copied = backend.query_definition(&plan.target, copy).await?;
        if original != copied {
            return Err(mismatch(source, copy, &original, &copied));
        }
    }
    Ok(())
}

fn mismatch(
    source: &Copyable,
    copy: &ObjectId,
    original: &QueryDefinition,
    copied: &QueryDefinition,
) -> ExecError {
    ExecError::Verify(format!(
        "query {} differs from its copy {copy}: the source lists {} with {} filters, the copy {} with {}",
        source.name,
        original.type_key,
        original.filters.len(),
        copied.type_key,
        copied.filters.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn definition(type_key: &str, filters: usize) -> QueryDefinition {
        QueryDefinition {
            type_key: type_key.into(),
            filters: (0..filters).map(|n| json!({ "n": n })).collect(),
        }
    }

    #[test]
    fn a_mismatch_names_the_query_and_both_definitions() {
        let source = Copyable {
            icon: None,
            id: ObjectId::new("q1"),
            type_key: "query".into(),
            name: "Open".into(),
            markdown: String::new(),
            blocks: Vec::new(),
            scalars: Default::default(),
            references: Default::default(),
            body_links: Vec::new(),
            mentions: Vec::new(),
            members: Vec::new(),
            template: None,
        };
        let error = mismatch(
            &source,
            &ObjectId::new("q2"),
            &definition("task", 1),
            &definition("note", 0),
        );
        let ExecError::Verify(text) = error else {
            panic!("expected a verify error, got {error:?}");
        };
        assert!(text.contains("query Open differs from its copy q2"));
        assert!(text.contains("the source lists task with 1 filters"));
        assert!(text.contains("the copy note with 0"));
    }
}
