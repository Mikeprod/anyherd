//! The schema step 0 the command line checks: the creations and the refused types.

use anyherd_backend::{plan_type_creation, Backend};
use anyherd_core::schema::{SchemaError, SchemaStep};
use anyherd_move::Copyable;
use anyhow::Result;

/// What step 0 finds for the types the move copies: the creations the approval
/// screen would ask about, and each refused type (key, reason).
pub(super) struct SchemaCheck {
    pub(super) steps: Vec<String>,
    pub(super) refused: Vec<(String, String)>,
}

/// Step 0 for each type the move copies, once each, in plan order.
pub(super) async fn schema_check<B: Backend>(
    backend: &B,
    source: &anyherd_core::SpaceId,
    target: &anyherd_core::SpaceId,
    sources: &[Copyable],
) -> Result<SchemaCheck> {
    let mut keys: Vec<&str> = Vec::new();
    for copy in sources {
        if !keys.contains(&copy.type_key.as_str()) {
            keys.push(copy.type_key.as_str());
        }
    }
    let mut check = SchemaCheck {
        steps: Vec::new(),
        refused: Vec::new(),
    };
    for key in keys {
        match plan_type_creation(backend, source, target, key).await? {
            Ok(steps) => check.steps.extend(steps.iter().map(step_text)),
            Err(error) => check
                .refused
                .push((key.to_owned(), refusal_text(key, &error))),
        }
    }
    Ok(check)
}

pub(super) fn step_text(step: &SchemaStep) -> String {
    match step {
        SchemaStep::CreateProperty { key, format } => {
            format!("create property {key} ({format})")
        }
        SchemaStep::AddProperty {
            type_key,
            key,
            format,
            section,
        } => format!(
            "add property {key} ({format}{}) to type {type_key}",
            section_suffix(section.as_deref())
        ),
        SchemaStep::CreateType {
            key,
            name,
            properties,
            plural_name,
        } => format!(
            "create type {key} ({name}{}) with properties {}",
            plural_suffix(plural_name.as_deref()),
            properties
                .iter()
                .map(|def| format!("{}{}", def.key, section_suffix(def.section.as_deref())))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// ", plural manual-types" for a type with a plural name, else nothing.
pub(super) fn plural_suffix(plural: Option<&str>) -> String {
    plural
        .map(|plural| format!(", plural {plural}"))
        .unwrap_or_default()
}

/// " in featured" or " in hidden" for a property with a section, else nothing.
pub(super) fn section_suffix(section: Option<&str>) -> String {
    section
        .map(|section| format!(" in {section}"))
        .unwrap_or_default()
}

pub(super) fn refusal_text(key: &str, error: &SchemaError) -> String {
    format!("type {key} cannot be created: {error}; the move holds its objects out")
}
