use super::PropertyDef;

/// Rewrites a source property key to the target's key for the same built-in
/// property. The source may name a built-in in camel case (`lastOpenedDate`) while
/// the target lists it in snake case (`last_opened_date`). The API refuses a
/// create under the camel-case key, and the planner would otherwise plan one.
///
/// A key is rewritten only when the target has its snake-case form and no property
/// under the key itself. Formats are not changed here, so a format clash is still
/// found by `check_type`. Pure.
#[must_use]
pub fn map_built_in_keys(source: &[PropertyDef], space: &[PropertyDef]) -> Vec<PropertyDef> {
    source
        .iter()
        .map(|def| {
            let snake = snake_case(&def.key);
            let maps = snake != def.key
                && !space.iter().any(|have| have.key == def.key)
                && space.iter().any(|have| have.key == snake);
            if maps {
                PropertyDef {
                    key: snake,
                    ..def.clone()
                }
            } else {
                def.clone()
            }
        })
        .collect()
}

/// Puts the source and the target type on the same spelling of each built-in. The
/// app shows a built-in in snake case, but a type's definitions may store it in camel
/// case, on either side. Both sides go through `map_built_in_keys` against the target
/// space's properties, so a built-in matches whichever way each side stores it. Pure.
#[must_use]
pub fn align_built_in_keys(
    source: &[PropertyDef],
    target: Option<&[PropertyDef]>,
    space: &[PropertyDef],
) -> (Vec<PropertyDef>, Option<Vec<PropertyDef>>) {
    (
        map_built_in_keys(source, space),
        target.map(|target| map_built_in_keys(target, space)),
    )
}

/// `lastOpenedDate` becomes `last_opened_date`. Keys without capitals are unchanged.
fn snake_case(key: &str) -> String {
    let mut out = String::with_capacity(key.len() + 4);
    for (index, c) in key.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if index > 0 {
                out.push('_');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
