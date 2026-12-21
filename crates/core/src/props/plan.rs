use super::PropertyValue;

use crate::ObjectId;

/// One object in a plan: its current value and whether the write would change it.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanRow {
    pub id: ObjectId,
    pub from: Option<PropertyValue>,
    pub changes: bool,
}

/// What setting one property on a set of objects would do.
#[derive(Debug, Clone, PartialEq)]
pub struct SetPlan {
    pub key: String,
    pub value: PropertyValue,
    pub rows: Vec<PlanRow>,
}

impl SetPlan {
    /// Objects whose value would change. Only these are written.
    #[must_use]
    pub fn writes(&self) -> Vec<ObjectId> {
        self.rows
            .iter()
            .filter(|row| row.changes)
            .map(|row| row.id.clone())
            .collect()
    }
}

/// Plans the write. `current` pairs each object with its value for `key`, or
/// `None` when the property is not set on it. Objects already holding `value` are kept
/// in the plan but not written.
#[must_use]
pub fn plan_set(
    key: &str,
    value: &PropertyValue,
    current: &[(ObjectId, Option<PropertyValue>)],
) -> SetPlan {
    let rows = current
        .iter()
        .map(|(id, from)| PlanRow {
            id: id.clone(),
            from: from.clone(),
            changes: from.as_ref() != Some(value),
        })
        .collect();
    SetPlan {
        key: key.to_owned(),
        value: value.clone(),
        rows,
    }
}
