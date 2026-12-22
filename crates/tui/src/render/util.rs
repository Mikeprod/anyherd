use ratatui::layout::Rect;

use anyherd_core::ObjectId;

use crate::state::AppState;

/// `text` cut to the copy screen's width, so a long line does not wrap.
pub(super) fn fit(text: &str) -> String {
    const WIDTH: usize = 70;
    if text.chars().count() <= WIDTH {
        return text.to_owned();
    }
    let cut: String = text.chars().take(WIDTH - 1).collect();
    format!("{cut}~")
}

pub(super) fn display_name(name: &str, fallback: &str) -> String {
    if name.trim().is_empty() {
        fallback.to_owned()
    } else {
        name.to_owned()
    }
}

pub(super) fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

pub(super) fn object_label(state: &AppState, id: &ObjectId) -> String {
    state
        .objects
        .ready()
        .and_then(|objects| objects.iter().find(|object| &object.id == id))
        .map_or_else(
            || id.to_string(),
            |object| display_name(&state.object_name(object), "(untitled)"),
        )
}

/// The space's name, or its id when the spaces are not loaded or do not have it.
pub(super) fn space_label(state: &AppState, id: &anyherd_core::SpaceId) -> String {
    state
        .spaces
        .ready()
        .and_then(|spaces| spaces.iter().find(|space| space.id == *id))
        .map_or_else(|| id.to_string(), |space| space.name.clone())
}
