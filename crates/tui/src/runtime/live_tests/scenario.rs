use super::*;

use anyherd_core::{ObjectId, PropertyValue, SpaceId};

use crate::state::AppState;

use crate::update::{update, Msg};

use anyherd_backend::HttpBackend;

use crossterm::event::KeyCode;

use crate::bulk::{rows_now, Row};

use crate::state::BulkStage;

/// Drives the app through both flows. Returns the first failed check.
pub(super) async fn scenario(backend: &HttpBackend, space: &SpaceId) -> Result<(), String> {
    let mut state = AppState::new();
    let cmds = update(&mut state, Msg::Init);
    run_cmds(&mut state, backend, cmds).await;
    select_space(&mut state, backend, space).await?;
    let (first, second) = filter_to_probes(&mut state, backend).await?;
    cancel_and_preview_without_writing(&mut state, backend, space, &first).await?;
    refuse_a_property_the_task_lacks(&mut state, backend).await?;
    write_first_probe_by_typed_count(&mut state, backend, space, &first, &second).await?;
    bulk_write_both_probes_with_a_wrong_then_right_count(
        &mut state, backend, space, &first, &second,
    )
    .await
}

/// Moves the selection down the space list until the test space is active.
async fn select_space(
    state: &mut AppState,
    backend: &HttpBackend,
    space: &SpaceId,
) -> Result<(), String> {
    for _ in 0..50 {
        if state.active_space().map(|s| &s.id) == Some(space) {
            break;
        }
        press(state, backend, KeyCode::Char('j')).await;
    }
    expect(
        state.active_space().map(|s| &s.id) == Some(space),
        "test space is selected",
    )
}

/// Filters the list to the two probes and returns them, in list order.
async fn filter_to_probes(
    state: &mut AppState,
    backend: &HttpBackend,
) -> Result<(ObjectId, ObjectId), String> {
    press(state, backend, KeyCode::Char('/')).await;
    type_text(state, backend, PROBE_FILTER).await;
    press(state, backend, KeyCode::Enter).await;
    expect(state.filter_error.is_none(), "probe filter applies")?;
    expect(
        state.visible_objects().len() == 2,
        "filter shows exactly the two probes",
    )?;
    let first = state.visible_objects()[0].id.clone();
    let second = state.visible_objects()[1].id.clone();
    Ok((first, second))
}

/// `e` then Esc on the property list, and `e`, Done, then Esc at the preview: nothing is written.
async fn cancel_and_preview_without_writing(
    state: &mut AppState,
    backend: &HttpBackend,
    space: &SpaceId,
    first: &ObjectId,
) -> Result<(), String> {
    press(state, backend, KeyCode::Char('e')).await;
    expect(picker_open(state), "e opens the property list")?;
    press(state, backend, KeyCode::Esc).await;
    expect(state.bulk.is_none(), "Esc closes the property list")?;

    press(state, backend, KeyCode::Char('e')).await;
    select(state, backend, "done").await?;
    press(state, backend, KeyCode::Enter).await;
    type_text(state, backend, "true").await;
    press(state, backend, KeyCode::Enter).await;
    expect(
        preview_writes(state) == Some(1),
        "done=true previews one change",
    )?;
    press(state, backend, KeyCode::Esc).await;
    expect(state.bulk.is_none(), "Esc closes the preview")?;
    expect(
        read(backend, space, first, "done").await?.is_none(),
        "Esc wrote nothing",
    )
}

/// `e` with the list expanded: a property the task does not define is refused, and the
/// list says why.
async fn refuse_a_property_the_task_lacks(
    state: &mut AppState,
    backend: &HttpBackend,
) -> Result<(), String> {
    press(state, backend, KeyCode::Char('e')).await;
    for _ in 0..30 {
        press(state, backend, KeyCode::Char('j')).await;
    }
    press(state, backend, KeyCode::Enter).await; // expand
    let off = rows_now(state)
        .iter()
        .position(|row| matches!(row, Row::Off(p) if p.key == "description"))
        .ok_or("description is not listed as a greyed row")?;
    for _ in 0..30 {
        press(state, backend, KeyCode::Char('k')).await;
    }
    for _ in 0..off {
        press(state, backend, KeyCode::Char('j')).await;
    }
    press(state, backend, KeyCode::Enter).await;
    expect(
        matches!(state.bulk.as_ref().map(|e| &e.stage), Some(BulkStage::Choosing { message: Some(m), .. }) if m.contains("not a property of this type")),
        "a greyed property explains why it cannot be set",
    )?;
    press(state, backend, KeyCode::Esc).await;
    expect(state.bulk.is_none(), "Esc closes the list")
}

/// `e`, Done, then the typed count: the first probe is written and the second is not.
async fn write_first_probe_by_typed_count(
    state: &mut AppState,
    backend: &HttpBackend,
    space: &SpaceId,
    first: &ObjectId,
    second: &ObjectId,
) -> Result<(), String> {
    press(state, backend, KeyCode::Char('e')).await;
    select(state, backend, "done").await?;
    press(state, backend, KeyCode::Enter).await;
    type_text(state, backend, "true").await;
    press(state, backend, KeyCode::Enter).await;
    expect(
        preview_writes(state) == Some(1),
        "done=true previews one change",
    )?;
    press(state, backend, KeyCode::Char('1')).await;
    press(state, backend, KeyCode::Enter).await;
    expect(state.bulk.is_none(), "the typed count closes the edit")?;
    expect(
        state
            .info
            .as_deref()
            .is_some_and(|info| info.contains("set done on 1 object")),
        "info reports the write",
    )?;
    expect(
        read(backend, space, first, "done").await? == Some(PropertyValue::Checkbox(true)),
        "first probe has done=true",
    )?;
    expect(
        read(backend, space, second, "done").await?.is_none(),
        "second probe untouched by e",
    )
}

/// `g` on both probes: a wrong count keeps the preview open and writes nothing, and the
/// right count writes `done=false` to both.
async fn bulk_write_both_probes_with_a_wrong_then_right_count(
    state: &mut AppState,
    backend: &HttpBackend,
    space: &SpaceId,
    first: &ObjectId,
    second: &ObjectId,
) -> Result<(), String> {
    press(state, backend, KeyCode::Tab).await;
    press(state, backend, KeyCode::Char(' ')).await;
    press(state, backend, KeyCode::Char('j')).await;
    press(state, backend, KeyCode::Char(' ')).await;
    expect(state.selected.len() == 2, "both probes are selected")?;
    press(state, backend, KeyCode::Char('g')).await;
    expect(picker_open(state), "g opens the property list")?;
    select(state, backend, "done").await?;
    press(state, backend, KeyCode::Enter).await;
    type_text(state, backend, "false").await;
    press(state, backend, KeyCode::Enter).await;
    expect(preview_writes(state) == Some(2), "g previews two changes")?;
    press(state, backend, KeyCode::Char('1')).await;
    press(state, backend, KeyCode::Enter).await;
    expect(
        preview_writes(state) == Some(2),
        "a wrong count keeps the preview open",
    )?;
    expect(
        read(backend, space, first, "done").await? == Some(PropertyValue::Checkbox(true)),
        "wrong count wrote nothing",
    )?;
    press(state, backend, KeyCode::Backspace).await;
    press(state, backend, KeyCode::Char('2')).await;
    press(state, backend, KeyCode::Enter).await;
    expect(state.bulk.is_none(), "the right count closes the edit")?;
    expect(
        state
            .info
            .as_deref()
            .is_some_and(|info| info.contains("set done on 2 objects")),
        "info reports the bulk write",
    )?;
    for id in [first, second] {
        expect(
            read(backend, space, id, "done").await? == Some(PropertyValue::Checkbox(false)),
            "both probes have done=false",
        )?;
    }
    Ok(())
}
