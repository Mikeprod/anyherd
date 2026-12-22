use super::{error, Backend};

use anyherd_core::schema::{
    align_built_in_keys, check_type, creation_steps, with_plural_name, PropertyDef, SchemaError,
    SchemaStep,
};

use anyherd_core::SpaceId;

pub use error::{BackendError, Result};

/// Step 0 for one type. Reads the source type, the target's types and properties,
/// and plans the creations with `creation_steps`. Reads only. The outer error is
/// a failed read; the inner one is a refusal the user must see.
pub async fn plan_type_creation<B: Backend>(
    backend: &B,
    source: &SpaceId,
    target: &SpaceId,
    type_key: &str,
) -> Result<std::result::Result<Vec<SchemaStep>, SchemaError>> {
    let source_name = backend
        .types(source)
        .await?
        .into_iter()
        .find(|ty| ty.key == type_key)
        .map(|ty| ty.name)
        .ok_or_else(|| BackendError::Config(format!("the source space has no type {type_key}")))?;
    let raw_source_defs = backend.type_property_defs(source, type_key).await?;
    let plural = backend.type_plural_name(source, type_key).await?;
    let target_has_type = backend
        .types(target)
        .await?
        .iter()
        .any(|ty| ty.key == type_key);
    let target_defs = if target_has_type {
        Some(backend.type_property_defs(target, type_key).await?)
    } else {
        None
    };
    let space_defs: Vec<PropertyDef> = backend
        .properties(target)
        .await?
        .into_iter()
        .map(|property| PropertyDef::new(&property.key, &property.format))
        .collect();

    // The target type may store a built-in in camel case too, so both sides are aligned.
    let (source_defs, target_defs) =
        align_built_in_keys(&raw_source_defs, target_defs.as_deref(), &space_defs);
    let check = check_type(&source_defs, target_defs.as_deref());
    let steps = creation_steps(type_key, &source_name, &source_defs, &check, &space_defs);
    Ok(steps.map(|steps| with_plural_name(steps, plural.as_deref())))
}

/// Runs approved schema steps in order, stopping at the first failure. Steps
/// already done are not undone. After a failure, plan again rather than
/// re-running the list, because a re-plan skips what now exists.
pub async fn apply_schema_steps<B: Backend>(
    backend: &B,
    space: &SpaceId,
    steps: &[SchemaStep],
) -> Result<()> {
    for step in steps {
        match step {
            SchemaStep::CreateProperty { key, format } => {
                backend.create_property(space, key, format).await?;
            }
            SchemaStep::AddProperty {
                type_key,
                key,
                format,
                section,
            } => {
                backend
                    .add_type_property(space, type_key, key, format, section.as_deref())
                    .await?;
            }
            SchemaStep::CreateType {
                key,
                name,
                properties,
                plural_name,
            } => {
                backend
                    .create_type(space, key, name, properties, plural_name.as_deref())
                    .await?;
            }
        }
    }
    Ok(())
}
