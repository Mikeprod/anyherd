use super::*;

use crate::update::ObjectFailure;

use anyherd_core::{
    plan_set, type_properties, value_for_format, writable_properties, ObjectId, Property,
    PropertyValue, SpaceId,
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::state::{AppState, BulkStage};

use crate::update::Cmd;

pub(super) fn value_key(state: &mut AppState, key: KeyEvent) -> Vec<Cmd> {
    match key.code {
        KeyCode::Esc => {
            state.bulk = None;
            vec![]
        }
        KeyCode::Enter => submit_value(state),
        KeyCode::Backspace => {
            if let Some(draft) = value_draft(state) {
                draft.pop();
            }
            vec![]
        }
        KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
            if let Some(draft) = value_draft(state) {
                draft.push(ch);
            }
            vec![]
        }
        _ => vec![],
    }
}

/// Enter at the value: parse it for the property's format, then read the current values.
pub(super) fn submit_value(state: &mut AppState) -> Vec<Cmd> {
    let Some((property, draft)) = value_text(state) else {
        return vec![];
    };
    let value = match value_for_format(&property.key, &property.format, &draft) {
        Ok(value) => value,
        Err(error) => {
            set_value_error(state, error.to_string());
            return vec![];
        }
    };
    let Some(space) = state.active_space().map(|space| space.id.clone()) else {
        return vec![];
    };
    let key = property.key.clone();
    set_stage(state, BulkStage::Reading { property, value });
    vec![Cmd::ReadCurrentValues {
        space,
        key,
        targets: targets(state),
    }]
}

/// The choices arrived: build the picker. Nothing to pick from is an error.
pub fn on_choices_loaded(
    state: &mut AppState,
    space: SpaceId,
    result: Result<(Vec<Property>, Vec<Vec<String>>), String>,
) -> Vec<Cmd> {
    if !matches!(stage(state), Some(BulkStage::Loading)) || !is_active_space(state, &space) {
        return vec![];
    }
    match result {
        Ok((properties, type_lists)) => {
            let on_type = type_properties(&properties, &type_lists);
            let everything = writable_properties(&properties);
            if everything.is_empty() {
                state.bulk = None;
                state.notice = Some("no property in this space can be edited".to_owned());
                return vec![];
            }
            // With nothing on the type, show the space's properties so the reason is visible.
            let expanded = on_type.is_empty();
            let message = expanded.then(|| {
                "The type of these objects has no property that can be set here".to_owned()
            });
            set_stage(
                state,
                BulkStage::Choosing {
                    on_type,
                    everything,
                    expanded,
                    cursor: 0,
                    message,
                },
            );
        }
        Err(error) => {
            state.bulk = None;
            state.notice = Some(error);
        }
    }
    vec![]
}

/// The current values arrived: plan the change and show the preview.
pub fn on_current_values_loaded(
    state: &mut AppState,
    space: SpaceId,
    key: String,
    result: Result<Vec<(ObjectId, Option<PropertyValue>)>, ObjectFailure>,
) -> Vec<Cmd> {
    let Some(BulkStage::Reading { property, value }) = stage(state).cloned() else {
        return vec![];
    };
    if !is_active_space(state, &space) || property.key != key {
        return vec![];
    }
    match result {
        Ok(current) => show_preview(state, &property, value, &current),
        Err(failure) => {
            state.bulk = None;
            state.notice = Some(format!(
                "could not read {key}{}: {}",
                state.on_object(failure.object.as_ref()),
                failure.text
            ));
            vec![]
        }
    }
}

pub(super) fn show_preview(
    state: &mut AppState,
    property: &Property,
    value: PropertyValue,
    current: &[(ObjectId, Option<PropertyValue>)],
) -> Vec<Cmd> {
    let plan = plan_set(&property.key, &value, current);
    if plan.writes().is_empty() {
        let total = plan.rows.len();
        state.bulk = None;
        state.info = Some(format!(
            "{} already holds {value} on {}; nothing to write",
            property.name,
            objects_word(total)
        ));
        return vec![];
    }
    set_stage(
        state,
        BulkStage::Preview {
            plan,
            typed: String::new(),
            error: None,
        },
    );
    vec![]
}
