use super::{
    creation_order, expected_body, has_markdown_body, read_back_body, source_for, Candidate,
    Copyable, Duplicate, ExecError, ReusedFile, TargetMatches,
};

use std::collections::BTreeMap;

use anyterm_backend::Backend;

use anyterm_core::body_link;

use anyterm_core::plan::Plan;

use anyterm_core::{ObjectId, SpaceId};

/// The moved objects that would be a second object in the target: each has no
/// exact match there, and the target has objects with its name and type. An
/// object already copied (`made`, from an earlier run) is not one. A file the target
/// holds with the same name and bytes is not one either: it is reused (ADR-0037). Reads only.
pub async fn find_duplicates<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    made: &BTreeMap<ObjectId, ObjectId>,
) -> Result<Vec<Duplicate>, ExecError> {
    Ok(find_target_matches(backend, plan, sources, made)
        .await?
        .duplicates)
}

/// `find_duplicates`, with the files the target already holds as well. Reads only.
pub async fn find_target_matches<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    made: &BTreeMap<ObjectId, ObjectId>,
) -> Result<TargetMatches, ExecError> {
    let mut found = Vec::new();
    let mut reused_files = Vec::new();
    for id in creation_order(plan, sources)? {
        if made.contains_key(&id) {
            continue;
        }
        let source = source_for(sources, &id)?;
        // A template has its own match rule (`template_copy`), not the duplicate check.
        if source.type_key == "template" {
            continue;
        }
        if source.type_key == "file" {
            if let Some(existing) = same_file_in_target(backend, plan, source)
                .await
                .map_err(|error| error.for_object(&id))?
            {
                reused_files.push(ReusedFile {
                    source: id,
                    name: source.name.clone(),
                    existing,
                });
                continue;
            }
        }
        // A body without mentions is compared as it is: it can match exactly.
        if source.mentions.is_empty()
            && existing_copy(
                backend,
                &plan.target,
                source,
                &expected_body(plan, source, &std::collections::BTreeMap::new())?,
            )
            .await
            .map_err(|error| error.for_object(&id))?
            .is_some()
        {
            continue;
        }
        let existing = candidates(backend, &plan.target, source)
            .await
            .map_err(|error| error.for_object(&id))?;
        if !existing.is_empty() {
            found.push(Duplicate {
                source: id,
                name: source.name.clone(),
                type_key: source.type_key.clone(),
                body: source.markdown.clone(),
                values: source.scalars.clone(),
                existing,
            });
        }
    }
    Ok(TargetMatches {
        duplicates: found,
        reused_files,
    })
}

/// A file in the target with the moved file's name and the same bytes. Anytype returns an
/// existing file's id for an upload of the same bytes (`docs/API-NOTES.md`), so such a
/// file is reused and not uploaded. The moved file is read only when a target file has
/// its name.
pub(super) async fn same_file_in_target<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
) -> Result<Option<ObjectId>, ExecError> {
    let same_name: Vec<_> = backend
        .objects(&plan.target, Some("file"))
        .await?
        .into_iter()
        .filter(|summary| summary.name == source.name)
        .collect();
    if same_name.is_empty() {
        return Ok(None);
    }
    let moved = backend.download_file(&plan.source, &source.id).await?;
    for summary in same_name {
        if backend.download_file(&plan.target, &summary.id).await? == moved {
            return Ok(Some(summary.id));
        }
    }
    Ok(None)
}

/// The target's objects with the source's name and type, each with its body and
/// the values the move sets.
pub(super) async fn candidates<B: Backend>(
    backend: &B,
    target: &SpaceId,
    source: &Copyable,
) -> Result<Vec<Candidate>, ExecError> {
    let mut found = Vec::new();
    for summary in backend.objects(target, Some(&source.type_key)).await? {
        if summary.name != source.name {
            continue;
        }
        let body = target_body(backend, target, source, &summary.id).await?;
        let stored = backend.object_properties(target, &summary.id).await?;
        let values = source
            .scalars
            .keys()
            .filter_map(|key| stored.get(key).map(|value| (key.clone(), value.clone())))
            .collect();
        found.push(Candidate {
            id: summary.id,
            body,
            values,
        });
    }
    Ok(found)
}

/// The body of a target object, as the duplicate check compares it. The API has no
/// markdown export for a file, a collection or a query, so those have an empty body.
async fn target_body<B: Backend>(
    backend: &B,
    target: &SpaceId,
    source: &Copyable,
    id: &ObjectId,
) -> Result<String, ExecError> {
    if !has_markdown_body(&source.type_key) {
        return Ok(String::new());
    }
    Ok(read_back_body(
        &backend.object_markdown(target, id).await?,
        source,
    ))
}

/// An object already in the target that equals the copy: the same name and type,
/// the property values the move sets, and the same body. Its id is used, so a
/// move run again does not make the same object twice. The target adds its own
/// properties, so only the moved ones are compared. A body with mentions is read
/// back flattened to names, so it does not match and is created as before. A type
/// with no markdown body (a file, a collection, a query) is never matched by content.
pub(super) async fn existing_copy<B: Backend>(
    backend: &B,
    target: &SpaceId,
    source: &Copyable,
    markdown: &str,
) -> Result<Option<ObjectId>, ExecError> {
    if !has_markdown_body(&source.type_key) {
        return Ok(None);
    }
    for candidate in backend.objects(target, Some(&source.type_key)).await? {
        if candidate.name != source.name {
            continue;
        }
        let values = backend.object_properties(target, &candidate.id).await?;
        let same_values = source
            .scalars
            .iter()
            .all(|(key, value)| values.get(key) == Some(value));
        if !same_values {
            continue;
        }
        let body = target_body(backend, target, source, &candidate.id).await?;
        if body_link::comparable(&body) == body_link::comparable(markdown) {
            return Ok(Some(candidate.id));
        }
    }
    Ok(None)
}
