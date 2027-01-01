//! What the API key may do in each space, and the user's own role there. Pure.

use std::collections::BTreeMap;

use crate::SpaceId;

/// What a key may do in a space. `Unknown` when the API did not say: it is shown as
/// unknown and refuses nothing, so Anytype itself decides on the write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Permission {
    Read,
    ReadWrite,
    #[default]
    Unknown,
}

impl Permission {
    /// The value of the API's `permission` field.
    #[must_use]
    pub fn from_api(text: &str) -> Self {
        match text.trim() {
            "read" => Self::Read,
            "readwrite" => Self::ReadWrite,
            _ => Self::Unknown,
        }
    }

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::ReadWrite => "read and write",
            Self::Unknown => "unknown",
        }
    }
}

/// What a key may do, as a whole and in each space.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeyAccess {
    /// The permission of the key's grant.
    pub permission: Permission,
    /// True when the key reaches only the spaces in `spaces`.
    pub restricted: bool,
    pub spaces: BTreeMap<SpaceId, Permission>,
}

impl KeyAccess {
    /// The permission in `space`. A space that is not listed has the key's own
    /// permission, unless the key is limited to the listed ones.
    #[must_use]
    pub fn of(&self, space: &SpaceId) -> Permission {
        match self.spaces.get(space) {
            Some(permission) => *permission,
            None if self.restricted => Permission::Unknown,
            None => self.permission,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_values_map_to_labels() {
        assert_eq!(Permission::from_api("read").label(), "read");
        assert_eq!(Permission::from_api("readwrite").label(), "read and write");
        assert_eq!(Permission::from_api("").label(), "unknown");
        assert_eq!(Permission::from_api("admin").label(), "unknown");
    }

    #[test]
    fn a_listed_space_uses_its_own_permission() {
        let access = KeyAccess {
            permission: Permission::ReadWrite,
            restricted: true,
            spaces: BTreeMap::from([(SpaceId::new("s1"), Permission::Read)]),
        };
        assert_eq!(access.of(&SpaceId::new("s1")), Permission::Read);
        assert_eq!(access.of(&SpaceId::new("s2")), Permission::Unknown);
    }

    #[test]
    fn an_unlisted_space_of_an_unrestricted_key_uses_the_key_permission() {
        let access = KeyAccess {
            permission: Permission::Read,
            ..KeyAccess::default()
        };
        assert_eq!(access.of(&SpaceId::new("s9")), Permission::Read);
    }
}
