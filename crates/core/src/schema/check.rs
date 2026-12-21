use super::PropertyDef;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeCheck {
    /// The target has no type with this key. Ask before creating it.
    Absent,
    /// The target type defines every source property in the same format.
    Same,
    /// The target type lacks these properties and conflicts with none. Offer to create them.
    NeedsProperties(Vec<PropertyDef>),
    /// Some properties exist in the target in another format. Phase two, with the
    /// properties it lacks listed too.
    Conflict {
        keys: Vec<String>,
        missing: Vec<PropertyDef>,
    },
}

/// Compares the source type's properties with the target type's. `target` is `None`
/// when the target has no type with the key. Extra target properties are ignored.
#[must_use]
pub fn check_type(source: &[PropertyDef], target: Option<&[PropertyDef]>) -> TypeCheck {
    let Some(target) = target else {
        return TypeCheck::Absent;
    };
    let mut conflicts = Vec::new();
    let mut missing = Vec::new();
    for wanted in source {
        match target.iter().find(|have| have.key == wanted.key) {
            None => missing.push(wanted.clone()),
            Some(have) if have.format != wanted.format => conflicts.push(wanted.key.clone()),
            Some(_) => {}
        }
    }
    if !conflicts.is_empty() {
        TypeCheck::Conflict {
            keys: conflicts,
            missing,
        }
    } else if !missing.is_empty() {
        TypeCheck::NeedsProperties(missing)
    } else {
        TypeCheck::Same
    }
}
