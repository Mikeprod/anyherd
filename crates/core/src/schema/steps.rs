use super::{PropertyDef, SchemaError, SchemaStep, TypeCheck};

/// Formats the create route accepts without options (`docs/API-NOTES.md`,
/// "Types and properties, create and archive, live").
pub(super) fn creatable_without_options(format: &str) -> bool {
    matches!(
        format,
        "text" | "number" | "date" | "checkbox" | "url" | "email" | "phone" | "objects"
    )
}

/// Plans the creations that make the target type match the source. `check` is
/// the result of `check_type`, `space` holds the properties the target space
/// already has. Properties are created first, then the type, so every key a
/// type names exists by then.
pub fn creation_steps(
    type_key: &str,
    type_name: &str,
    source: &[PropertyDef],
    check: &TypeCheck,
    space: &[PropertyDef],
) -> Result<Vec<SchemaStep>, SchemaError> {
    let (needed, new_type) = match check {
        TypeCheck::Same => return Ok(Vec::new()),
        TypeCheck::Conflict { keys, .. } => {
            return Err(SchemaError::Conflict { keys: keys.clone() })
        }
        TypeCheck::Absent => (source.to_vec(), true),
        TypeCheck::NeedsProperties(missing) => (missing.clone(), false),
    };
    let mut steps = Vec::new();
    for def in &needed {
        match space.iter().find(|have| have.key == def.key) {
            Some(have) if have.format != def.format => {
                return Err(SchemaError::FormatClash {
                    key: def.key.clone(),
                    have: have.format.clone(),
                    want: def.format.clone(),
                })
            }
            Some(_) => {}
            None if creatable_without_options(&def.format) => {
                steps.push(SchemaStep::CreateProperty {
                    key: def.key.clone(),
                    format: def.format.clone(),
                });
            }
            None => {
                return Err(SchemaError::Unsupported {
                    key: def.key.clone(),
                    format: def.format.clone(),
                })
            }
        }
    }
    if new_type {
        steps.push(SchemaStep::CreateType {
            key: type_key.to_owned(),
            name: type_name.to_owned(),
            properties: needed.clone(),
            plural_name: None,
        });
    } else {
        steps.extend(needed.iter().map(|def| SchemaStep::AddProperty {
            type_key: type_key.to_owned(),
            key: def.key.clone(),
            format: def.format.clone(),
            section: def.section.clone(),
        }));
    }
    Ok(steps)
}

/// Gives each type creation the source's plural name. Other steps are unchanged, and
/// so is every step when the source has no plural name. An existing target type keeps
/// its own plural name, so only creations take one.
#[must_use]
pub fn with_plural_name(steps: Vec<SchemaStep>, plural: Option<&str>) -> Vec<SchemaStep> {
    steps
        .into_iter()
        .map(|step| match step {
            SchemaStep::CreateType {
                key,
                name,
                properties,
                ..
            } => SchemaStep::CreateType {
                key,
                name,
                properties,
                plural_name: plural.map(str::to_owned),
            },
            other => other,
        })
        .collect()
}

/// Joins the steps of several types into one run. Properties come first, once
/// each, because two types may need the same property: the second planned step
/// would then create it twice. Added properties are also deduplicated. Type steps
/// keep their order.
#[must_use]
pub fn order_steps(per_type: Vec<Vec<SchemaStep>>) -> Vec<SchemaStep> {
    let mut properties: Vec<SchemaStep> = Vec::new();
    let mut rest: Vec<SchemaStep> = Vec::new();
    for step in per_type.into_iter().flatten() {
        let seen = match &step {
            SchemaStep::CreateProperty { key, .. } => properties
                .iter()
                .any(|s| matches!(s, SchemaStep::CreateProperty { key: k, .. } if k == key)),
            SchemaStep::AddProperty { type_key, key, .. } => rest.iter().any(|s| {
                matches!(s, SchemaStep::AddProperty { type_key: t, key: k, .. } if t == type_key && k == key)
            }),
            SchemaStep::CreateType { .. } => false,
        };
        if seen {
            continue;
        }
        match step {
            SchemaStep::CreateProperty { .. } => properties.push(step),
            _ => rest.push(step),
        }
    }
    properties.extend(rest);
    properties
}
