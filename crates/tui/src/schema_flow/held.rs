use super::*;

use anyherd_core::schema::{order_steps, SchemaError, SchemaStep};

use crate::review::Review;

/// The objects the move would copy whose type cannot be created in the target.
pub fn held_objects(review: &Review, types: &[TypeSteps]) -> Vec<Held> {
    let refused: Vec<(&str, &str)> = types
        .iter()
        .filter_map(|ty| match &ty.result {
            Err(reason) => Some((ty.type_key.as_str(), reason.as_str())),
            Ok(_) => None,
        })
        .collect();
    review
        .rows()
        .into_iter()
        .filter(|row| review.plan().to_move.contains(&row.id))
        .filter_map(|row| {
            let (_, reason) = refused
                .iter()
                .find(|(key, _)| *key == row.type_key.as_str())?;
            Some(Held {
                id: row.id,
                name: row.name,
                type_key: row.type_key,
                reason: (*reason).to_owned(),
            })
        })
        .collect()
}

/// How many creations approving `types` would run: the steps of every type, each once.
pub fn creation_count(types: &[TypeSteps]) -> usize {
    order_steps(ok_steps(types)).len()
}

/// The key each creation is approved by, in the order the creations run: the
/// key of the property or type it creates.
pub fn creation_names(types: &[TypeSteps]) -> Vec<String> {
    order_steps(ok_steps(types))
        .iter()
        .map(|step| match step {
            SchemaStep::CreateProperty { key, .. }
            | SchemaStep::AddProperty { key, .. }
            | SchemaStep::CreateType { key, .. } => key.clone(),
        })
        .collect()
}

pub(super) fn ok_steps(types: &[TypeSteps]) -> Vec<Vec<SchemaStep>> {
    types
        .iter()
        .filter_map(|ty| ty.result.as_ref().ok().cloned())
        .collect()
}

/// A sentence for a refusal, for the screen and the status line.
pub fn describe_refusal(error: &SchemaError) -> String {
    match error {
        SchemaError::FormatClash { key, have, want } => {
            format!("property {key} is {have} in the target but {want} in the source")
        }
        SchemaError::Unsupported { key, format } => format!(
            "property {key} ({format}) must be created, and that format needs options, which are not supported yet"
        ),
        SchemaError::Conflict { keys } => format!(
            "properties {} differ in format; a second phase handles this",
            keys.join(", ")
        ),
    }
}
