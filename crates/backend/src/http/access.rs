use std::collections::BTreeMap;

use anyherd_core::access::{KeyAccess, Permission};
use anyherd_core::SpaceId;
use serde::Deserialize;

use super::HttpBackend;
use crate::error::Result;

/// `WhoamiResponse` in the spec. Only the grant is read. A legacy key has none.
#[derive(Debug, Deserialize)]
struct Whoami {
    #[serde(default)]
    grant: Option<WhoamiGrant>,
}

#[derive(Debug, Deserialize)]
struct WhoamiGrant {
    #[serde(default)]
    permission: String,
    #[serde(default)]
    restricted: bool,
    #[serde(default)]
    spaces: Option<Vec<GrantSpace>>,
}

#[derive(Debug, Deserialize)]
struct GrantSpace {
    id: String,
    #[serde(default)]
    permission: String,
}

/// `ListResponse-MemberRow`: only the count is read.
#[derive(Debug, Deserialize)]
struct MemberCount {
    #[serde(default)]
    total: usize,
}

#[derive(Debug, Deserialize)]
struct MemberRow {
    #[serde(default)]
    role: String,
}

impl From<Whoami> for KeyAccess {
    fn from(whoami: Whoami) -> Self {
        let Some(grant) = whoami.grant else {
            return Self::default();
        };
        let spaces: BTreeMap<SpaceId, Permission> = grant
            .spaces
            .unwrap_or_default()
            .into_iter()
            .map(|space| {
                (
                    SpaceId::new(space.id),
                    Permission::from_api(&space.permission),
                )
            })
            .collect();
        Self {
            permission: Permission::from_api(&grant.permission),
            restricted: grant.restricted,
            spaces,
        }
    }
}

impl HttpBackend {
    /// `spaces=true` also lists the spaces of a key that covers every space.
    pub(super) async fn key_access(&self) -> Result<KeyAccess> {
        let whoami: Whoami = self.get_json("/v2/auth/whoami?spaces=true").await?;
        Ok(whoami.into())
    }

    /// The member list has a `total`, so one row is enough to see if a space is shared.
    pub(super) async fn shared_role(&self, space: &SpaceId) -> Result<Option<String>> {
        let members: MemberCount = self
            .get_json(&format!("/v2/spaces/{space}/members?limit=1"))
            .await?;
        if members.total < 2 {
            return Ok(None);
        }
        let me: MemberRow = self
            .get_json(&format!("/v2/spaces/{space}/members/me"))
            .await?;
        Ok(Some(me.role).filter(|role| !role.is_empty()))
    }
}
