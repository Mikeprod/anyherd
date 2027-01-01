//! Pure domain types. No IO, no serialisation, no backend knowledge.
//!
//! Fields follow `docs/DESIGN.md` section 3 where the API confirms them.
//! Fields the API has not confirmed yet (`type_key`, `tags`, `archived`,
//! `updated_at`) are deliberately absent. See `docs/API-NOTES.md`.

use std::fmt;

pub mod access;
pub mod body_link;
pub mod filter;
pub mod mention;
pub mod plan;
pub mod props;
pub mod schema;
pub mod snippet;
pub use filter::{parse as parse_filter, Filter, FilterError};
pub use props::{
    is_writable_format, plan_set, type_properties, value_for_format, writable_properties, PlanRow,
    Property, PropertyError, PropertyValue, SetPlan,
};

macro_rules! string_id {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(String);

        impl $name {
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

string_id!(
    /// Identifier of a space, as returned by `GET /v2/spaces`.
    SpaceId
);
string_id!(
    /// Identifier of an object, as returned by the objects endpoints.
    ObjectId
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Space {
    pub id: SpaceId,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSummary {
    pub id: ObjectId,
    pub space: SpaceId,
    pub name: String,
    /// The type key from the list row (`type`). Empty when the row did not say.
    pub type_key: String,
    /// For a template: the type key it applies to. None for every other object.
    pub template_for: Option<String>,
    /// For a template: true when it is the default template of its type. False for
    /// every other object.
    pub template_default: bool,
}

/// An object type, from `GET /v2/spaces/{space_id}/types` (`TypeRow`).
/// The row has no id in the spec (`docs/API-NOTES.md`), so the key identifies it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectType {
    pub key: String,
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_display_their_value() {
        assert_eq!(SpaceId::new("bafy123").to_string(), "bafy123");
        assert_eq!(ObjectId::new("obj-1").as_str(), "obj-1");
    }

    #[test]
    fn ids_compare_by_value() {
        assert_eq!(SpaceId::new("a"), SpaceId::new("a"));
        assert_ne!(SpaceId::new("a"), SpaceId::new("b"));
    }
}
