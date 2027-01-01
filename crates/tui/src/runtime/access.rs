use anyherd_backend::Backend;
use anyherd_core::SpaceId;

use crate::access_flow::{LoadedAccess, SpaceAccess};

/// Reads the key's permissions, and the user's own role in each shared space. A read
/// that fails leaves that value unknown: the badge is extra, so it raises no error.
pub(super) async fn load_access<B: Backend>(backend: &B, spaces: &[SpaceId]) -> LoadedAccess {
    let key = backend.key_access().await.unwrap_or_default();
    let mut loaded = LoadedAccess {
        key: key.permission,
        ..LoadedAccess::default()
    };
    for space in spaces {
        let role = backend.shared_role(space).await.ok().flatten();
        let access = SpaceAccess {
            permission: key.of(space),
            role,
        };
        loaded.spaces.insert(space.clone(), access);
    }
    loaded
}
