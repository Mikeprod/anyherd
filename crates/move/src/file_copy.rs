//! Copies of file objects (DESIGN.md section 7, step 3).
//!
//! A file is moved by download from the source space and upload to the target.
//! The copy has a new id (`docs/API-NOTES.md`, "Copy ids, live spike").

use std::collections::BTreeMap;

use anyherd_backend::Backend;
use anyherd_core::plan::Plan;
use anyherd_core::{ObjectId, SpaceId};

use crate::exec::{Copyable, ExecError};
#[cfg(test)]
mod tests;

/// Downloads the file object `source` from `source_space` and uploads it to
/// `target` under the same name. Returns the id of the new file.
pub async fn copy_file<B: Backend>(
    backend: &B,
    source_space: &SpaceId,
    target: &SpaceId,
    source: &Copyable,
) -> Result<ObjectId, ExecError> {
    let data = backend.download_file(source_space, &source.id).await?;
    Ok(backend.upload_file(target, &source.name, &data).await?)
}

/// Checks, after the run's verify, that each copied file holds the bytes of its
/// source. Objects of other types are skipped.
pub async fn verify<B: Backend>(
    backend: &B,
    plan: &Plan,
    sources: &[Copyable],
    copies: &BTreeMap<ObjectId, ObjectId>,
) -> Result<(), ExecError> {
    for id in &plan.to_move {
        let source = sources
            .iter()
            .find(|s| &s.id == id)
            .ok_or_else(|| ExecError::MissingSource(id.clone()))?;
        if source.type_key != "file" {
            continue;
        }
        let copy = copies
            .get(id)
            .ok_or_else(|| ExecError::NoCopy(id.clone()))?;
        check_copy(backend, plan, source, copy).await?;
    }
    Ok(())
}

/// Compares the bytes of one source file with those of its copy.
async fn check_copy<B: Backend>(
    backend: &B,
    plan: &Plan,
    source: &Copyable,
    copy: &ObjectId,
) -> Result<(), ExecError> {
    let original = backend.download_file(&plan.source, &source.id).await?;
    let copied = backend.download_file(&plan.target, copy).await?;
    if original == copied {
        return Ok(());
    }
    Err(ExecError::Verify(format!(
        "file {} differs from its copy {copy}: {} bytes in the source, {} bytes in the copy",
        source.name,
        original.len(),
        copied.len()
    )))
}
