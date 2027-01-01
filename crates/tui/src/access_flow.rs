//! What the key may do in each space, and the refusal of a write in a space that is
//! read only. Pure: `runtime/access.rs` reads the values.

use std::collections::BTreeMap;

use anyherd_core::access::Permission;
use anyherd_core::SpaceId;

use crate::state::AppState;

#[cfg(test)]
mod tests;

/// What the Spaces pane shows for one space.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SpaceAccess {
    pub permission: Permission,
    /// The user's own role, in the API's word. Set for a shared space only.
    pub role: Option<String>,
}

/// The result of `Cmd::LoadAccess`. A read that failed gives the default: every
/// permission is unknown.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoadedAccess {
    /// The permission of the key as a whole, for the profile list.
    pub key: Permission,
    pub spaces: BTreeMap<SpaceId, SpaceAccess>,
}

pub fn on_loaded(state: &mut AppState, loaded: LoadedAccess) {
    if let Some(profile) = state.profiles.get_mut(state.active_profile) {
        profile.permission = loaded.key;
    }
    state.access = loaded.spaces;
}

pub fn is_read_only(state: &AppState, space: &SpaceId) -> bool {
    state
        .access
        .get(space)
        .is_some_and(|access| access.permission == Permission::Read)
}

/// True when the active space is read only. The notice then says that `action` is refused.
pub fn refuse_write(state: &mut AppState, action: &str) -> bool {
    let Some(space) = state.active_space().cloned() else {
        return false;
    };
    if !is_read_only(state, &space.id) {
        return false;
    }
    state.notice = Some(format!(
        "{action} is not allowed: your key can only read {}. Nothing was changed.",
        space.name
    ));
    true
}
